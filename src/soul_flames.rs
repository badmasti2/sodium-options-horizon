use horizon_client::hud::Rect;
use std::{cell::RefCell, collections::HashMap};

// Let the existing fire renderer consume the active resource pack's two soul sprites.
// The tiny lookup is reused and its rectangles are refreshed after atlas reloads.
thread_local! {static BLUE:RefCell<HashMap<String,Rect>>=RefCell::default();}
pub fn with_sprites(sprites: &HashMap<String, Rect>, paint: impl FnOnce(&HashMap<String, Rect>)) {
    if sodium_options::soul::selected()
        && let (Some(a), Some(b)) = (
            sprites.get("block/soul_fire_0"),
            sprites.get("block/soul_fire_1"),
        )
    {
        BLUE.with_borrow_mut(|map| {
            if map.is_empty() {
                map.insert("block/fire_0".into(), *a);
                map.insert("block/fire_1".into(), *b);
            } else {
                *map.get_mut("block/fire_0").unwrap() = *a;
                *map.get_mut("block/fire_1").unwrap() = *b;
            }
            paint(map);
        });
    } else {
        paint(sprites);
    }
}
