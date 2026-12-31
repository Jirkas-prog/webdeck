# Rebuild the checked-in Windows assets from app.svg. Requires Node.js and sharp.
$ErrorActionPreference = 'Stop'
node (Join-Path $PSScriptRoot 'render-icon.cjs')
if ($LASTEXITCODE -ne 0) { throw 'Could not render the Windows icon.' }
