use crate::{AppWindow, ProfileListItem, ProfileWindow, database};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel, Weak};

pub(crate) fn create_profile_selector(
    quiz: AppWindow,
) -> Result<ProfileWindow, Box<dyn std::error::Error>> {
    let library_path = database::LIBRARY_PATH;
    let rows = database::load_profiles(library_path)?;
    let profiles = ProfileWindow::new()?;
    profiles.set_profiles(profile_list_model(rows));

    let weak_profiles = profiles.as_weak();
    profiles.on_profile_selected(move || {
        let Some(profiles) = weak_profiles.upgrade() else {
            return;
        };

        if let Err(error) = quiz.show().and_then(|()| profiles.hide()) {
            eprintln!("Could not switch to the quiz window: {error}");
        }
    });

    let weak_profiles = profiles.as_weak();
    profiles.on_save_profile(move |name| {
        let name = name.trim();
        if name.is_empty() {
            return "Enter a profile name.".into();
        }

        refresh_profiles(
            &weak_profiles,
            database::save_profile(library_path, name),
            "save",
        )
    });

    let weak_profiles = profiles.as_weak();
    profiles.on_delete_profile(move |id| {
        let Ok(id) = id.parse::<i64>() else {
            return "Could not identify the profile.".into();
        };

        refresh_profiles(
            &weak_profiles,
            database::delete_profile(library_path, id),
            "delete",
        )
    });

    Ok(profiles)
}

fn refresh_profiles(
    window: &Weak<ProfileWindow>,
    result: rusqlite::Result<Vec<database::Profile>>,
    action: &str,
) -> SharedString {
    match result {
        Ok(rows) => {
            if let Some(window) = window.upgrade() {
                window.set_profiles(profile_list_model(rows));
            }
            SharedString::default()
        }
        Err(error) => {
            eprintln!("Could not {action} profile: {error}");
            format!("Could not {action} the profile. Try again.").into()
        }
    }
}

fn profile_list_model(profiles: Vec<database::Profile>) -> ModelRc<ProfileListItem> {
    let items = profiles
        .into_iter()
        .map(|profile| ProfileListItem {
            id: profile.id.to_string().into(),
            name: profile.name.into(),
        })
        .collect::<VecModel<_>>();
    ModelRc::new(items)
}
