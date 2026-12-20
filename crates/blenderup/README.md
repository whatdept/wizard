# blenderup

Blender update integration for wizard: install, update, launch and remove Blender builds from Rust.

## API

| Module | Purpose |
| --- | --- |
| `install` | Download, verify and unpack a Blender release (stable or daily) with progress callbacks |
| `config` | Settings (`settings.toml`), installed versions, links, default version, remove/link operations |
| `daily` | builder.blender.org build list, LTS detection, version matching |
| `archive` | Full release listing from download.blender.org |
| `downloader` | Streaming download with progress callback, SHA256 verification |
| `extractor` | `.zip`, `.tar.xz` and `.dmg` extraction with path sanitization |
| `version` | Download URL construction, version string validation, local daily discovery |
| `os` | Platform detection, executable paths, launching Blender |

## Usage

```rust
use blenderup::{config, install};
use blenderup::install::{InstallOptions, InstallPhase};

// Install or update a version, reporting progress to the UI
let outcome = install::install(
    "5.0.0",
    InstallOptions {
        daily: false,
        set_default: true,
        skip_checksum: false,
    },
    |phase| match phase {
        InstallPhase::Downloading { downloaded, total } => { /* update progress bar */ }
        InstallPhase::Verifying => { /* ... */ }
        InstallPhase::Extracting => { /* ... */ }
    },
).await?;

// Launch Blender
let (executable, _) = config::resolve_executable(Some("5.0.0"))?;
blenderup::os::launch(&executable, &[], None)?;
```

The API is async (reqwest/tokio); run it from a tokio runtime or the app's async executor.

## Storage

* **Windows**: `%LOCALAPPDATA%\blenderup\versions`
* **macOS**: `~/Library/Application Support/blenderup/versions`
* **Linux**: `~/.local/share/blenderup/versions`

## Environment overrides

* `BLENDERUP_ROOT` — override the storage root directory
* `BLENDERUP_MIRROR_URL` — mirror for `https://download.blender.org/release`
