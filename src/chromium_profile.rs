//! A Chromium-family profile as the browser's `Local State` file describes
//! it, and the picture that stands for it.

use crate::choice::Picture;
use serde_json::Value;
use std::path::Path;

/// A profile as `Local State` describes it.
#[derive(Debug, PartialEq)]
pub struct Profile {
    /// The profile's folder, such as "Profile 1".
    pub dir: String,
    pub name: String,
    /// The account photo's file name inside the profile's folder.
    pub photo_file: Option<String>,
    /// The built-in avatar's file name inside the browser's Avatars folder.
    pub avatar_file: Option<&'static str>,
    /// The avatar's 0xAARRGGBB color.
    pub color: Option<u32>,
}

/// The profiles in a `Local State` document, or only the default profile
/// when the document is missing or unreadable.
pub fn profiles(local_state: &str) -> Vec<Profile> {
    let json: Value = serde_json::from_str(local_state).unwrap_or_default();
    let Some(cache) = json["profile"]["info_cache"].as_object() else {
        return vec![Profile::from_info("Default", &Value::Null)];
    };
    cache
        .iter()
        .map(|(dir, info)| Profile::from_info(dir, info))
        .collect()
}

impl Profile {
    /// What Chrome shows for the profile, found under the browser's
    /// `data_dir`: its photo, else its built-in avatar, else its initial.
    pub fn picture(&self, data_dir: &Path) -> Picture {
        let photo = self
            .photo_file
            .as_ref()
            .map(|f| data_dir.join(&self.dir).join(f));
        // Chrome downloads the avatars it shows into this folder.
        let avatar = self.avatar_file.map(|f| data_dir.join("Avatars").join(f));
        match photo.into_iter().chain(avatar).find(|path| path.exists()) {
            Some(path) => Picture::Photo(path.to_string_lossy().into()),
            None => Picture::Initial(self.color),
        }
    }

    fn from_info(dir: &str, info: &Value) -> Self {
        let name = info["name"].as_str().unwrap_or(dir).into();
        // Chrome's rule: the photo when asked for, or instead of an avatar
        // nobody picked.
        let photo_wanted =
            info["use_gaia_picture"] == true || info["is_using_default_avatar"] == true;
        let photo_file = info["gaia_picture_file_name"]
            .as_str()
            .filter(|f| photo_wanted && !f.is_empty());
        // Chrome writes colors as signed 32-bit numbers.
        let color_keys = ["default_avatar_fill_color", "profile_highlight_color"];
        let color = color_keys
            .iter()
            .find_map(|key| info[*key].as_i64())
            .map(|c| c as u32);
        Self {
            dir: dir.into(),
            name,
            photo_file: photo_file.map(String::from),
            avatar_file: info["avatar_icon"].as_str().and_then(avatar_file),
            color,
        }
    }
}

/// The file of a built-in avatar, from Local State's address for it.
fn avatar_file(address: &str) -> Option<&'static str> {
    let index: usize = address
        .strip_prefix("chrome://theme/IDR_PROFILE_AVATAR_")?
        .parse()
        .ok()?;
    AVATAR_FILES.get(index.checked_sub(FIRST_AVATAR)?).copied()
}

/// Chrome's built-in avatars, numbered from FIRST_AVATAR, from
/// chrome/browser/profiles/profile_avatar_icon_util.cc. Number 26 is the
/// placeholder Chrome draws itself, which gets the initial here.
const FIRST_AVATAR: usize = 27;
const AVATAR_FILES: [&str; 29] = [
    "avatar_origami_cat.png",
    "avatar_origami_corgi.png",
    "avatar_origami_dragon.png",
    "avatar_origami_elephant.png",
    "avatar_origami_fox.png",
    "avatar_origami_monkey.png",
    "avatar_origami_panda.png",
    "avatar_origami_penguin.png",
    "avatar_origami_pinkbutterfly.png",
    "avatar_origami_rabbit.png",
    "avatar_origami_unicorn.png",
    "avatar_illustration_basketball.png",
    "avatar_illustration_bike.png",
    "avatar_illustration_bird.png",
    "avatar_illustration_cheese.png",
    "avatar_illustration_football.png",
    "avatar_illustration_ramen.png",
    "avatar_illustration_sunglasses.png",
    "avatar_illustration_sushi.png",
    "avatar_illustration_tamagotchi.png",
    "avatar_illustration_vinyl.png",
    "avatar_abstract_avocado.png",
    "avatar_abstract_cappuccino.png",
    "avatar_abstract_icecream.png",
    "avatar_abstract_icewater.png",
    "avatar_abstract_melon.png",
    "avatar_abstract_onigiri.png",
    "avatar_abstract_pizza.png",
    "avatar_abstract_sandwich.png",
];

#[cfg(test)]
mod tests {
    use super::*;

    fn profile(dir: &str, name: &str) -> Profile {
        Profile {
            dir: dir.into(),
            name: name.into(),
            photo_file: None,
            avatar_file: None,
            color: None,
        }
    }

    #[test]
    fn finds_the_file_of_a_built_in_avatar() {
        let file = |address| avatar_file(address);
        assert_eq!(
            file("chrome://theme/IDR_PROFILE_AVATAR_29"),
            Some("avatar_origami_dragon.png")
        );
        assert_eq!(
            file("chrome://theme/IDR_PROFILE_AVATAR_55"),
            Some("avatar_abstract_sandwich.png")
        );
        assert_eq!(file("chrome://theme/IDR_PROFILE_AVATAR_26"), None);
        assert_eq!(file("chrome://theme/IDR_PROFILE_AVATAR_56"), None);
        assert_eq!(
            file("chrome://theme/IDR_PROFILE_AVATAR_PLACEHOLDER_LARGE"),
            None
        );
    }

    #[test]
    fn reads_profile_folders_and_names() {
        let json = r#"{"profile":{"info_cache":{
            "Default":{"name":"Personal"},"Profile 1":{"name":"Work"}}}}"#;
        assert_eq!(
            profiles(json),
            [profile("Default", "Personal"), profile("Profile 1", "Work")]
        );
    }

    #[test]
    fn reads_the_account_photo_and_the_avatar_color() {
        let json = r#"{"profile":{"info_cache":{"Default":{"name":"Me",
            "gaia_picture_file_name":"Google Profile Picture.png","use_gaia_picture":true,"default_avatar_fill_color":-16747854}}}}"#;
        let me = &profiles(json)[0];
        assert_eq!(me.photo_file.as_deref(), Some("Google Profile Picture.png"));
        assert_eq!(me.color, Some(0xFF00_72B2));
    }

    #[test]
    fn leaves_the_photo_out_when_chrome_is_told_to_show_an_avatar() {
        let json = r#"{"profile":{"info_cache":{"Default":{"name":"Me",
            "gaia_picture_file_name":"Google Profile Picture.png","use_gaia_picture":false}}}}"#;
        assert_eq!(profiles(json)[0].photo_file, None);
    }

    #[test]
    fn shows_the_photo_instead_of_an_avatar_nobody_picked() {
        let json = r#"{"profile":{"info_cache":{"Default":{"name":"Me",
            "gaia_picture_file_name":"Google Profile Picture.png","use_gaia_picture":false,
            "is_using_default_avatar":true}}}}"#;
        assert_eq!(
            profiles(json)[0].photo_file.as_deref(),
            Some("Google Profile Picture.png")
        );
    }

    #[test]
    fn falls_back_to_default_profile_without_local_state() {
        assert_eq!(profiles(""), [profile("Default", "Default")]);
    }
}
