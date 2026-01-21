rustc -Clink-arg=/DEBUG:NONE .\quine.rs

$objects = @{
    ReferenceObject = (Get-Content -Path .\quine.rs)
    DifferenceObject = (.\quine.exe)
}

$diff = Compare-Object @objects
if ($diff -eq $null) {
    Write-Output "PASSED"
} else {
    Write-Output $diff
}

Remove-Item .\quine.exe
