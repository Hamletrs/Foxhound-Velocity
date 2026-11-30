# Read whole frame-meter windows from a FoxHound log, including while the game is running.
param(
    [Parameter(Mandatory)][string]$Log,
    [Parameter(Mandatory)][DateTimeOffset]$Start,
    [Parameter(Mandatory)][DateTimeOffset]$End
)
$ErrorActionPreference = 'Stop'
if ($End -le $Start) { throw 'The end must follow the start.' }
$pattern = '^(\S+Z)\s+INFO victory_gpu::frame_times: frame times: (\d+) frames, median [\d.]+ ms, p95 [\d.]+, p99 [\d.]+, longest ([\d.]+); (\d+) over 50 ms, (\d+) over 100 ms'
$previous = $null
$frames = $over50 = $over100 = $windows = 0
$seconds = $longest = 0.0
$file = [IO.File]::Open((Resolve-Path -LiteralPath $Log).Path, 'Open', 'Read', 'ReadWrite')
$reader = [IO.StreamReader]::new($file)
try {
    while ($null -ne ($line = $reader.ReadLine())) {
        if ($line -notmatch $pattern) { continue }
        $stamp = [DateTimeOffset]::Parse($Matches[1])
        if ($stamp -gt $End) { break }
        if ($null -ne $previous -and $previous -ge $Start) {
            if ($stamp -le $previous) { throw 'Frame-meter timestamps are out of order.' }
            $seconds += ($stamp - $previous).TotalSeconds
            $frames += [int]$Matches[2]
            $longest = [Math]::Max($longest, [double]$Matches[3])
            $over50 += [int]$Matches[4]
            $over100 += [int]$Matches[5]
            $windows++
        }
        $previous = $stamp
    }
} finally { $reader.Dispose() }
if ($frames -eq 0) { throw 'No complete frame-meter windows between these markers.' }
[pscustomobject]@{
    startUtc = $Start.UtcDateTime.ToString('o')
    endUtc = $End.UtcDateTime.ToString('o')
    windows = $windows
    completeWindowSeconds = $seconds
    frames = $frames
    fps = $frames / $seconds
    meanFrameMs = 1000 * $seconds / $frames
    longestFrameMs = $longest
    framesOver50ms = $over50
    framesOver100ms = $over100
}
