use std::io::Result;

fn main() -> Result<()> {
    if std::env::var("CARGO_CFG_WINDOWS").is_ok() {
        winresource::WindowsResource::new()
            .set_icon("assets/Wizard.ico")
            .compile()?;
    }

    Ok(())
}
