use crate::api::cert;
use crate::error::Result;
use colored::Colorize;

pub fn run_setup() -> Result<()> {
    println!("\n{}", "=== Threads CLI Setup ===".bold().cyan());
    println!("\n  This will set up a local Certificate Authority for seamless OAuth login.");
    println!("  The CA certificate will be installed into your system trust store.\n");

    // Generate or load CA
    let (_ca_cert_pem, _ca_key_pem) = cert::ensure_ca()?;
    println!("  {}", "CA certificate ready ✓".green());

    // Check if already trusted
    if cert::is_ca_trusted() {
        println!(
            "  {}",
            "CA is already trusted by your system ✓".green()
        );
        println!(
            "\n  You're all set! Run {} for automatic login.",
            "threads login".cyan()
        );
        return Ok(());
    }

    // Install CA
    cert::install_ca()?;

    // Verify
    if cert::is_ca_trusted() {
        println!(
            "\n  {}",
            "Setup complete! Run threads login for automatic login.".green()
        );
    } else {
        println!(
            "\n  {}",
            "CA was installed but verification failed. You may need to restart your browser.".yellow()
        );
    }

    Ok(())
}
