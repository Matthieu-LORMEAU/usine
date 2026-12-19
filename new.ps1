# Creates a new project from this blueprint. Needs only git.
# Windows PowerShell 5.1 or PowerShell 7. Usage: new.ps1 <project-name> [parent-folder]
param([string]$Name, [string]$Parent = (Get-Location).Path)
$ErrorActionPreference = 'Stop'

$repo = if ($env:BLUEPRINT_REPO) { $env:BLUEPRINT_REPO } else { 'https://github.com/Matthieu-LORMEAU/usine.git' }
$ref = if ($env:BLUEPRINT_REF) { $env:BLUEPRINT_REF } else { 'main' }

if (-not $Name) { $Name = Read-Host 'Project name' }
if ($Name -cnotmatch '^[a-z][a-z0-9-]{0,38}[a-z0-9]$') {
  throw 'Project name: 2-40 characters, lowercase letters, digits and dashes, starting with a letter.'
}
$dest = Join-Path $Parent $Name
if (Test-Path $dest) { throw "$dest already exists." }

$tmp = $null
try {
  if ($env:BLUEPRINT_DIR) {
    # a local copy of the blueprint (used by its own CI)
    $src = Join-Path $env:BLUEPRINT_DIR 'template'
  } else {
    $tmp = Join-Path ([IO.Path]::GetTempPath()) ([Guid]::NewGuid().ToString())
    git -c core.autocrlf=false clone --quiet --depth 1 --branch $ref $repo $tmp
    if ($LASTEXITCODE) { throw 'git clone failed.' }
    $src = Join-Path $tmp 'template'
  }
  Copy-Item $src $dest -Recurse -Force

  # Replace the name without changing line endings or adding a byte-order mark.
  $utf8 = New-Object System.Text.UTF8Encoding $false
  Get-ChildItem $dest -Recurse -File -Force | ForEach-Object {
    $text = [IO.File]::ReadAllText($_.FullName)
    if ($text.Contains('__PROJECT_NAME__')) {
      [IO.File]::WriteAllText($_.FullName, $text.Replace('__PROJECT_NAME__', $Name), $utf8)
    }
  }

  Push-Location $dest
  try {
    git init --quiet
    git symbolic-ref HEAD refs/heads/main
    git add -A
    git ls-files '*.sh' | ForEach-Object { git update-index --chmod=+x $_ }
    git commit --quiet -m 'Initial commit'
    $committed = if ($LASTEXITCODE) {
      'Created (not committed: set git user.name and user.email, then commit)'
    } else { 'Created and committed' }
  } finally { Pop-Location }
} finally {
  if ($tmp) { Remove-Item $tmp -Recurse -Force -ErrorAction SilentlyContinue }
}

Write-Host ""
Write-Host "${committed}: $dest"
Write-Host ""
Write-Host "Next:"
Write-Host "  cd $Name"
Write-Host "  docker compose run --rm dev     # shell with every tool (first time ~10 min, then seconds)"
Write-Host "  claude                          # inside it (or on your computer): describe the feature you want"
Write-Host "Edit the files with any editor. The README lists the commands."
# Every tool (Rust, Node, Postgres, browsers) lives in the dev container: Docker is all the computer needs.
if (-not (Get-Command docker -ErrorAction SilentlyContinue)) {
  Write-Warning 'Docker is missing: install it first, https://docs.docker.com/get-docker/'
}
