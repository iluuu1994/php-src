Write-Host "Upgrading clang"

$delay = 3
for ($attempt = 1; $attempt -le 3; $attempt++) {
    choco upgrade llvm -y --no-progress
    $exitCode = $LASTEXITCODE
    if ($exitCode -eq 0) {
        exit 0
    }
    if ($exitCode -notin @(-1, 1, 404) -or $attempt -eq 3) {
        exit $exitCode
    }
    Write-Host "Retrying clang setup in $delay seconds..."
    Start-Sleep -Seconds $delay
    $delay *= 2
}
