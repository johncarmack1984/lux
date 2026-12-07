// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod account;
mod buffer;
mod channel;
mod channels;
mod cloud;
mod cmd;
mod colors;
mod devices;
mod endpoints;
mod error;
mod fixture;
mod guest;
mod lock;
mod logger;
mod nudge;
mod plan;
mod remote;
mod scene;
mod settings;
mod setup;
mod sync;
#[cfg(desktop)]
mod tray;

use crate::lock::LockPolicy;
use buffer::LuxBuffer;
use channels::LuxChannels;
use cmd::*;
use devices::DmxOutput;
use plan::*;
use sync::*;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub async fn run() {
    // rustls 0.23 (pulled by rumqttc + reqwest) needs a process-level crypto
    // provider installed before any TLS use, or it panics. Install aws-lc-rs
    // explicitly.
    let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();

    let builder = setup(tauri::Builder::default(), |app| {
        // Restore the last-rendered universe so a restart brings the light back
        // to how the user left it (the seed default below only covers first
        // run). Done before autodetect spawns: selecting a device pushes the
        // current buffer to the output, which renders the restored state.
        if let Some(restored) = buffer::restore(app.handle()) {
            *app.state::<LuxBuffer>().buffer.lock_or_recover() = restored;
        }
        // Load the user's setups (migrating a legacy patch.json, or seeding the
        // default "Home" setup on first run) into state.
        app.manage(setup::load(app.handle()));
        // Cognito accounts (no-op unless the endpoints file configures them);
        // restore a signed-in session from the keychain in the background.
        // Register the Keychain store first — on iOS nothing else does, and the
        // restore below reads from it.
        account::init_keychain();
        app.manage(account::LuxAccount::load());
        account::restore_on_startup(app.handle());
        remote::connect(app.handle());
        #[cfg(desktop)]
        if let Err(e) = tray::build(app) {
            log::error!("tray setup failed: {e}");
        }
        // Auto-detect DMX devices (USB + network), select one, and populate the
        // tray (retries through cold-start); then keep the network node fed.
        devices::start_autodetect(app.handle());
        devices::start_keepalive(app.handle());
    });
    let default_buffer = LuxBuffer::from(vec![121, 255, 255, 0, 0, 42]);
    let default_channels = LuxChannels::default();
    let router = SyncEndpoint
        .into_procedures()
        .merge(CmdEndpoint.into_procedures())
        .merge(PlanEndpoint.into_procedures());
    let taurpc = ttipc::handler(router);
    let builder = builder
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_process::init())
        .plugin(logger::logger().build())
        .manage(default_buffer)
        .manage(default_channels)
        .manage(DmxOutput::default())
        .manage(cloud::LuxSync::default())
        .manage(nudge::LuxNudge::default())
        .manage(guest::LuxGuest::default())
        .manage(scene::LuxFade::default());
    // Window positioning relative to monitors and the tray, backing the
    // frontend's @tauri-apps/plugin-positioner API. Desktop-only: mobile has
    // no movable windows and no tray.
    #[cfg(desktop)]
    let builder = builder.plugin(tauri_plugin_positioner::init());
    // The self-updater is desktop-only (mobile updates ship through the App
    // Store), so add its plugin only when building for desktop — and not in
    // the Mac App Store flavor (`mas` feature), where the store owns updates
    // and App Review rejects self-updating apps.
    #[cfg(all(desktop, not(feature = "mas")))]
    let builder = builder.plugin(tauri_plugin_updater::Builder::new().build());
    builder
        .invoke_handler(taurpc)
        .run(tauri::generate_context!())
        .expect("error while running tauri application")
}

pub fn setup<R, F>(builder: tauri::Builder<R>, setup: F) -> tauri::Builder<R>
where
    R: tauri::Runtime,
    F: FnOnce(&tauri::App<R>) + Send + 'static,
{
    builder.setup(move |app| {
        setup(app);
        Ok(())
    })
}

pub fn ttipc_bindings() -> ttipc::Bindings {
    ttipc::Bindings::new()
        .method_case(ttipc::MethodCase::Snake)
        .router("createTauRPCProxy")
        .register::<CmdMethodsProcedures>()
        .register::<PlanMethodsProcedures>()
        .register::<SyncMethodsProcedures>()
        .register_events::<CmdEvent>()
        .register_events::<SyncEvent>()
}
