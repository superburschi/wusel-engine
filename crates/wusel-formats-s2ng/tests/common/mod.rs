// SPDX-License-Identifier: GPL-3.0-or-later

//! The player's own copy: `WUSEL_DATA_S2NG=<the game's folder> cargo test`. Without it there is nothing to test.

use std::sync::LazyLock;

use wusel_formats_s2ng::Data;

pub fn data() -> Option<&'static Data> {
    static DATA: LazyLock<Option<Data>> = LazyLock::new(|| Some(Data::open(std::env::var_os("WUSEL_DATA_S2NG")?).expect("the game's files")));
    DATA.as_ref()
}
