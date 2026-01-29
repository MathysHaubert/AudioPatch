use alsa::mixer::{Mixer, SelemId};
use futures_util::StreamExt;
use zbus::{Connection, dbus_proxy};
use std::error::Error;

#[dbus_proxy(
    interface = "org.freedesktop.ScreenSaver",
    default_service = "org.freedesktop.ScreenSaver",
    default_path = "/org/freedesktop/ScreenSaver"
)]
trait ScreenSaver {
    #[dbus_proxy(signal)]
    fn active_changed(&self, active: bool) -> zbus::Result<()>;
}

fn apply_alsa_fix() -> Result<(), Box<dyn Error>> {
    let mixer = Mixer::new("hw:1", false)?;

    let targets = vec![
        "Speaker", 
        "Headphone", 
        "Headset", 
        "rt1316-1", 
        "rt1316-2", 
    ];

    for name in targets {
        let sid = SelemId::new(name, 0);
        if let Some(selem) = mixer.find_selem(&sid) {
            if selem.has_playback_switch() {
                match selem.set_playback_switch_all(1) {
                    Ok(_) => println!("INFO: {} successfully unlocked.", name),
                    Err(e) => eprintln!("ERROR: Could not unlock {} : {}", name, e),
                }
            }
        }
    }

    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    // Initial fix on startup
    apply_alsa_fix().ok();

    let connection = Connection::session().await?;
    let proxy = ScreenSaverProxy::new(&connection).await?;
    let mut stream = proxy.receive_active_changed().await?;

    println!("Daemon ready, listening for KDE signals...");

    // Listen for login session
    while let Some(signal) = stream.next().await {
        if let Ok(args) = signal.args() {
            let is_lock = args.active;

            if !is_lock {
                println!("Unlock detected: Applying audio patch...");
                apply_alsa_fix().ok();
            } else {
                println!("Screen locked: Waiting...");
            }
        }
    }

    Ok(())
}