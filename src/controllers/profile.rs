use crate::{ProfileWindow, database};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

pub(crate) fn create_profile_selector() -> Result<ProfileWindow, Box<dyn std::error::Error>> {
    let profile_names = database::load_profile_names()?;
    let profiles = ProfileWindow::new()?;
    profiles.set_profile_names(profile_names_model(profile_names));

    let weak_profiles = profiles.as_weak();
    profiles.on_save_profile(move |name| {
        let name = name.trim();
        if name.is_empty() {
            return "Enter a profile name.".into();
        }

        match database::save_profile(name) {
            Ok(names) => {
                if let Some(profiles) = weak_profiles.upgrade() {
                    profiles.set_profile_names(profile_names_model(names));
                }
                SharedString::default()
            }
            Err(error) => {
                eprintln!("Could not save profile: {error}");
                "Could not save the profile. Try again.".into()
            }
        }
    });

    Ok(profiles)
}

fn profile_names_model(names: Vec<String>) -> ModelRc<SharedString> {
    let names = names
        .into_iter()
        .map(SharedString::from)
        .collect::<VecModel<_>>();
    ModelRc::new(names)
}
