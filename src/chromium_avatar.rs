//! Chrome's built-in avatars, which `Local State` names by address.

/// The file of a built-in avatar, from Local State's address for it.
pub fn avatar_file(address: &str) -> Option<&'static str> {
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

    #[test]
    fn finds_the_file_of_a_built_in_avatar() {
        let file = avatar_file;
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
}
