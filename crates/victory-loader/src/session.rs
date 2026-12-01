//! Serializes playable sessions and pipeline warmups across installation paths.
use anyhow::{Context, Result, bail, ensure};
use std::io;
use std::ptr::null;
use windows_sys::Win32::Foundation::{
    CloseHandle, ERROR_FILE_NOT_FOUND, HANDLE, WAIT_ABANDONED, WAIT_OBJECT_0, WAIT_TIMEOUT,
};
use windows_sys::Win32::System::{JobObjects::*, Threading::*};
use windows_sys::w;

const LOCK: *const u16 = w!("Global\\FoxHound.RenderSession.v1");
const WARM_JOB: *const u16 = w!("Global\\FoxHound.PipelineWarm.v1");
const JOB_QUERY: u32 = 0x0004;

struct Handle(HANDLE);

impl Handle {
    fn new(raw: HANDLE) -> io::Result<Self> {
        if raw.is_null() {
            Err(io::Error::last_os_error())
        } else {
            Ok(Self(raw))
        }
    }
}

impl Drop for Handle {
    fn drop(&mut self) {
        // SAFETY: owned Win32 handle.
        unsafe {
            CloseHandle(self.0);
        }
    }
}

pub struct Session(Handle);

impl Session {
    pub fn acquire() -> Result<Self> {
        // SAFETY: static wide name and default, non-inheritable security attributes.
        let mutex = Handle::new(unsafe { CreateMutexW(null(), 0, LOCK) })
            .context("opening the FoxHound session mutex")?;
        // SAFETY: wait on the live mutex without blocking.
        match unsafe { WaitForSingleObject(mutex.0, 0) } {
            WAIT_OBJECT_0 | WAIT_ABANDONED => {}
            WAIT_TIMEOUT => bail!(
                "FoxHound is already running or warming pipelines. Finish or cancel that session first."
            ),
            _ => {
                return Err(io::Error::last_os_error())
                    .context("acquiring the FoxHound session mutex");
            }
        }
        let session = Self(mutex);
        // A killed coordinator can release the mutex before Windows finishes
        // terminating its job. The job remains named until its last member exits.
        // Let the launcher drain the job on Skip before proceeding to the game.
        for attempt in 0..=50 {
            if open_warm_job()?.is_none() {
                return Ok(session);
            }
            if attempt < 50 {
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
        }
        bail!(
            "FoxHound pipeline workers are still shutting down. Try again when they have exited."
        );
    }

    pub fn contain_warmup(&self) -> Result<()> {
        // SAFETY: the session mutex protects creation of the named job.
        let job = Handle::new(unsafe { CreateJobObjectW(null(), WARM_JOB) })
            .context("creating the pipeline worker job")?;
        let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        // SAFETY: limits has the size and layout required for this information class.
        ensure!(
            unsafe {
                SetInformationJobObject(
                    job.0,
                    JobObjectExtendedLimitInformation,
                    (&raw const limits).cast(),
                    size_of_val(&limits) as u32,
                )
            } != 0,
            "setting pipeline job limits: {}",
            io::Error::last_os_error()
        );
        // SAFETY: current process pseudo-handle and live job. Descendants are
        // assigned automatically from creation, without a spawn-to-assign race.
        ensure!(
            unsafe { AssignProcessToJobObject(job.0, GetCurrentProcess()) } != 0,
            "joining the pipeline worker job: {}",
            io::Error::last_os_error()
        );
        // Keep the only owning job handle in this process until it exits.
        // Closing it earlier would terminate the coordinator too.
        std::mem::forget(job);
        Ok(())
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        // SAFETY: acquire and drop occur on the same command thread.
        unsafe {
            ReleaseMutex(self.0.0);
        }
    }
}

fn open_warm_job() -> Result<Option<Handle>> {
    // SAFETY: static wide name. The temporary handle is never inherited.
    match Handle::new(unsafe { OpenJobObjectW(JOB_QUERY, 0, WARM_JOB) }) {
        Ok(job) => Ok(Some(job)),
        Err(error) if error.raw_os_error() == Some(ERROR_FILE_NOT_FOUND as i32) => Ok(None),
        Err(error) => Err(error).context("checking for existing FoxHound pipeline workers"),
    }
}

pub fn require_warm_worker() -> Result<()> {
    let job = open_warm_job()?.context("pipeline worker launched without a coordinator")?;
    let mut member = 0;
    // SAFETY: member is writable and the job handle has query access.
    ensure!(
        unsafe { IsProcessInJob(GetCurrentProcess(), job.0, &mut member) } != 0 && member != 0,
        "pipeline worker is outside the coordinator's job"
    );
    Ok(())
}

/// Physical capacity, available RAM, and process commit headroom in bytes.
pub fn memory_status() -> io::Result<[u64; 3]> {
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    let mut status = MEMORYSTATUSEX {
        dwLength: size_of::<MEMORYSTATUSEX>() as u32,
        ..Default::default()
    };
    // SAFETY: the buffer and its length match the documented structure.
    if unsafe { GlobalMemoryStatusEx(&mut status) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok([
        status.ullTotalPhys,
        status.ullAvailPhys,
        status.ullAvailPageFile,
    ])
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader, Write};
    use std::process::{Command, Stdio};

    #[test]
    fn warm_job_blocks_sessions_and_kills_workers_on_cancel() -> Result<()> {
        const ROLE: &str = "FOXHOUND_SESSION_TEST_ROLE";
        let command = |role| {
            let mut command = Command::new(std::env::current_exe().unwrap());
            command.args([
                "--exact",
                "session::tests::warm_job_blocks_sessions_and_kills_workers_on_cancel",
                "--nocapture",
            ]);
            command.env(ROLE, role);
            command
        };
        match std::env::var(ROLE).as_deref() {
            Ok("worker") => {
                require_warm_worker()?;
                std::thread::sleep(std::time::Duration::from_secs(15));
            }
            Ok("coordinator") => {
                let guard = Session::acquire()?;
                guard.contain_warmup()?;
                let mut worker = command("worker").stdout(Stdio::null()).spawn()?;
                println!("worker={}", worker.id());
                io::stdout().flush()?;
                worker.wait()?;
            }
            _ => {
                let mut coordinator = command("coordinator").stdout(Stdio::piped()).spawn()?;
                let pipe = coordinator.stdout.take().unwrap();
                let result = (|| -> Result<()> {
                    let pid: u32 = BufReader::new(pipe)
                        .lines()
                        .map_while(std::result::Result::ok)
                        .find_map(|line| {
                            line.strip_prefix("worker=")
                                .and_then(|pid| pid.parse().ok())
                        })
                        .context("coordinator did not launch a worker")?;
                    // SAFETY: open only a synchronization handle for the synthetic child.
                    let worker = Handle::new(unsafe { OpenProcess(0x00100000, 0, pid) })?;
                    ensure!(
                        Session::acquire().is_err(),
                        "a second session obtained the mutex"
                    );
                    coordinator.kill()?;
                    coordinator.wait()?;
                    // SAFETY: both process and mutex are tested using live handles.
                    ensure!(
                        unsafe { WaitForSingleObject(worker.0, 5000) } == WAIT_OBJECT_0,
                        "worker survived coordinator cancellation"
                    );
                    let _guard = Session::acquire()?;
                    Ok(())
                })();
                if result.is_err() {
                    let _ = coordinator.kill();
                    let _ = coordinator.wait();
                }
                result?;
            }
        }
        Ok(())
    }
}
