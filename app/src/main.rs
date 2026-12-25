mod display;
mod tasks;

use std::ops::Deref;
use std::rc::Rc;

use dioxus::prelude::*;
use directories::ProjectDirs;
use organa_core::Database;

const STYLE: Asset = asset!("/assets/main.css");
const FONT: Asset = asset!("/assets/fonts/Nunito.ttf");

#[cfg(feature = "desktop")]
fn main() {
    use dioxus::desktop::{Config, LogicalSize, WindowBuilder};

    let window = WindowBuilder::new()
        .with_title("Organa")
        .with_inner_size(LogicalSize::new(1100.0, 760.0))
        .with_min_inner_size(LogicalSize::new(380.0, 480.0));
    let config = Config::new().with_window(window);
    // macOS needs the default Edit menu for copy/paste shortcuts.
    #[cfg(not(target_os = "macos"))]
    let config = config.with_menu(None);

    dioxus::LaunchBuilder::desktop()
        .with_cfg(config)
        .launch(App);
}

#[cfg(not(feature = "desktop"))]
fn main() {
    dioxus::launch(App);
}

#[derive(Clone)]
pub struct Db(Rc<Database>);

impl PartialEq for Db {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl Deref for Db {
    type Target = Database;

    fn deref(&self) -> &Database {
        &self.0
    }
}

fn open_database() -> Result<Db, String> {
    let dirs = ProjectDirs::from("dev", "takyara", "Organa").ok_or("no home directory found")?;
    let dir = dirs.data_dir();
    std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let db = Database::open(dir.join("organa.db")).map_err(|e| e.to_string())?;
    Ok(Db(Rc::new(db)))
}

#[component]
fn App() -> Element {
    let db = use_hook(open_database);

    rsx! {
        document::Style {
            "@font-face {{ font-family: 'Nunito'; font-weight: 200 1000; src: url('{FONT}') format('truetype'); }}"
        }
        document::Stylesheet { href: STYLE }
        match db {
            Ok(db) => rsx! { Shell { db } },
            Err(e) => rsx! { div { class: "fatal", "Could not open the database: {e}" } },
        }
    }
}

#[component]
fn Shell(db: Db) -> Element {
    use_context_provider(|| db);
    rsx! { tasks::TasksPage {} }
}
