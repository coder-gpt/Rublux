//! Rublux: wires the on-device store to the Slint UI.

pub mod catalog;
pub mod store;

use catalog::Slot;
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use store::{Outcome, Store};

slint::include_modules!();

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: slint::android::AndroidApp) {
    let dir = app.internal_data_path().expect("Android gave no data directory");
    slint::android::init(app).expect("failed to start the Android backend");
    run(dir).expect("Rublux stopped with an error");
}

fn color(rgb: u32) -> slint::Color {
    slint::Color::from_argb_encoded(0xff00_0000 | rgb)
}

fn model<T: Clone + 'static>(items: Vec<T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from(items))
}

fn today() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() / 86_400)
}

/// A bare avatar with the given items on it.
fn look(skin: usize, items: &[&catalog::Item]) -> Look {
    let tone = color(catalog::SKIN_TONES[skin.min(catalog::SKIN_TONES.len() - 1)]);
    let grey = color(0x8b8a99);
    let mut look = Look {
        skin: tone,
        shirt_color: grey,
        pants_color: color(0x5d5c6b),
        ..Default::default()
    };
    for i in items {
        let (c, a) = (color(i.color), color(i.accent));
        match i.slot {
            Slot::Hat => (look.hat, look.hat_color, look.hat_accent) = (i.style, c, a),
            Slot::Face => (look.face, look.face_color, look.face_accent) = (i.style, c, a),
            Slot::Shirt => (look.shirt, look.shirt_color, look.shirt_accent) = (i.style, c, a),
            Slot::Pants => (look.pants, look.pants_color, look.pants_accent) = (i.style, c, a),
            Slot::Back => (look.back, look.back_color, look.back_accent) = (i.style, c, a),
        }
    }
    look
}

fn experience_tile(store: &Store, e: &catalog::Experience) -> Tile {
    Tile {
        id: e.id as i32,
        name: e.name.into(),
        genre: e.genre.into(),
        blurb: e.blurb.into(),
        favorite: store.current().is_some_and(|a| a.favorites.contains(&e.id)),
    }
}

fn tiles<'a>(store: &Store, ids: impl Iterator<Item = &'a u32>) -> ModelRc<Tile> {
    model(
        ids.filter_map(|id| catalog::EXPERIENCES.iter().find(|e| e.id == *id))
            .map(|e| experience_tile(store, e))
            .collect(),
    )
}

/// Pushes everything the screens show from the store into the UI.
fn refresh(ui: &AppWindow, store: &Store) {
    let app = ui.global::<App>();
    let Some(account) = store.current() else {
        app.set_logged_in(false);
        return;
    };
    app.set_logged_in(true);
    app.set_username(account.username.as_str().into());
    app.set_bits(account.bits as i32);
    app.set_skin_index(account.skin as i32);
    app.set_daily_ready(account.last_claim_day < today());

    let worn: Vec<_> = Slot::ALL.iter().filter_map(|s| store.equipped_in(*s)).collect();
    app.set_my_look(look(account.skin, &worn));

    let query = app.get_query().trim().to_lowercase();
    let genre = app.get_genre() as usize;
    app.set_discover(model(
        catalog::EXPERIENCES
            .iter()
            .filter(|e| genre == 0 || catalog::GENRES.get(genre) == Some(&e.genre))
            .filter(|e| e.name.to_lowercase().contains(&query))
            .map(|e| experience_tile(store, e))
            .collect(),
    ));
    app.set_recommended(model(catalog::EXPERIENCES.iter().map(|e| experience_tile(store, e)).collect()));
    app.set_recent(tiles(store, account.recent.iter()));
    app.set_favorites(tiles(store, account.favorites.iter()));
    if let Some(e) = catalog::EXPERIENCES.iter().find(|e| e.id as i32 == app.get_selected().id) {
        app.set_selected(experience_tile(store, e));
    }

    let entry = |i: &catalog::Item| Entry {
        id: i.id as i32,
        name: i.name.into(),
        price: i.price as i32,
        owned: account.owned.contains(&i.id),
        equipped: account.equipped.contains(&i.id),
        head_only: matches!(i.slot, Slot::Hat | Slot::Face),
        look: look(account.skin, &[i]),
    };
    let in_slot = |index: i32| move |i: &&catalog::Item| Slot::ALL.get(index as usize) == Some(&i.slot);

    let shop_query = app.get_shop_query().trim().to_lowercase();
    let shop_slot = app.get_shop_slot(); // 0 is "All"
    app.set_shop(model(
        catalog::ITEMS
            .iter()
            .filter(|i| shop_slot == 0 || in_slot(shop_slot - 1)(i))
            .filter(|i| i.name.to_lowercase().contains(&shop_query))
            .map(entry)
            .collect(),
    ));
    app.set_wardrobe(model(
        catalog::ITEMS
            .iter()
            .filter(in_slot(app.get_wardrobe_slot()))
            .filter(|i| account.owned.contains(&i.id))
            .map(entry)
            .collect(),
    ));
}

pub fn run(data_dir: PathBuf) -> Result<(), Box<dyn std::error::Error>> {
    let ui = AppWindow::new()?;
    let store = Rc::new(RefCell::new(Store::open(&data_dir)?));
    let app = ui.global::<App>();

    let strings = |list: Vec<&str>| model(list.into_iter().map(SharedString::from).collect());
    app.set_genres(strings(catalog::GENRES.to_vec()));
    app.set_slots(strings(Slot::ALL.iter().map(|s| s.label()).collect()));
    app.set_shop_slots(strings(std::iter::once("All").chain(Slot::ALL.iter().map(|s| s.label())).collect()));
    app.set_skins(model(catalog::SKIN_TONES.iter().map(|c| color(*c)).collect()));

    // Runs a store action, shows any error (or a success note), then redraws.
    let act = {
        let ui = ui.as_weak();
        let store = store.clone();
        Rc::new(move |success: &str, action: &dyn Fn(&mut Store) -> Outcome| -> bool {
            let Some(ui) = ui.upgrade() else { return false };
            let result = action(&mut store.borrow_mut());
            let ok = result.is_ok();
            let message = result.err().unwrap_or_else(|| success.to_string());
            if !message.is_empty() {
                ui.global::<App>().invoke_notify(message.into());
            }
            refresh(&ui, &store.borrow());
            ok
        })
    };

    macro_rules! on {
        ($setter:ident, |$($arg:ident),*| $success:expr, |$s:ident| $body:expr) => {{
            let act = act.clone();
            app.$setter(move |$($arg),*| act($success, &|$s: &mut Store| $body));
        }};
    }
    on!(on_log_in, |u, p| "", |s| s.log_in(&u, &p));
    on!(on_sign_up, |u, p, c| "Welcome to Rublux!", |s| s.sign_up(&u, &p, &c));
    on!(on_change_password, |old, new| "Password changed.", |s| s.change_password(&old, &new));
    on!(on_delete_account, |p| "Account deleted.", |s| s.delete_account(&p));
    on!(on_buy, |id| "Added to your inventory.", |s| s.buy(id as u32));

    macro_rules! quiet {
        ($setter:ident, |$($arg:ident),*| $success:expr, |$s:ident| $body:expr) => {{
            let act = act.clone();
            app.$setter(move |$($arg),*| { act($success, &|$s: &mut Store| $body); });
        }};
    }
    quiet!(on_log_out, | | "", |s| s.log_out());
    quiet!(on_toggle_equip, |id| "", |s| s.toggle_equip(id as u32));
    quiet!(on_set_skin, |i| "", |s| s.set_skin(i as usize));
    quiet!(on_toggle_favorite, |id| "", |s| s.toggle_favorite(id as u32));
    quiet!(on_visit, |id| "", |s| s.visit(id as u32));
    quiet!(on_claim_daily, | | "You got 100 Bits.", |s| s.claim_daily(today()));
    quiet!(on_filters_changed, | | "", |_s| Ok(()));

    refresh(&ui, &store.borrow());
    ui.run()?;
    Ok(())
}
