//! Original catalog items and experiences. Nothing here comes from another platform.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    Hat,
    Face,
    Shirt,
    Pants,
    Back,
}

impl Slot {
    pub const ALL: [Slot; 5] = [Slot::Hat, Slot::Face, Slot::Shirt, Slot::Pants, Slot::Back];

    pub fn label(self) -> &'static str {
        match self {
            Slot::Hat => "Hats",
            Slot::Face => "Faces",
            Slot::Shirt => "Shirts",
            Slot::Pants => "Pants",
            Slot::Back => "Back",
        }
    }
}

#[derive(Debug)]
pub struct Item {
    pub id: u32,
    pub name: &'static str,
    pub slot: Slot,
    pub price: u32,
    /// Shape variant understood by `ui/avatar.slint`.
    pub style: i32,
    pub color: u32,
    pub accent: u32,
}

macro_rules! item {
    ($id:expr, $name:expr, $slot:ident, $price:expr, $style:expr, $color:expr, $accent:expr) => {
        Item { id: $id, name: $name, slot: Slot::$slot, price: $price, style: $style, color: $color, accent: $accent }
    };
}

pub const ITEMS: &[Item] = &[
    item!(1, "Classic Cap", Hat, 0, 1, 0xe5484d, 0xffffff),
    item!(2, "Night Beanie", Hat, 80, 2, 0x3b3f5c, 0x8e7dff),
    item!(3, "Gold Crown", Hat, 750, 3, 0xf5c542, 0xe5484d),
    item!(4, "Top Hat", Hat, 300, 4, 0x17171c, 0x7c5cff),
    item!(5, "Studio Headset", Hat, 220, 5, 0x22c58b, 0x17171c),
    item!(10, "Smile", Face, 0, 1, 0x1b1b22, 0xffffff),
    item!(11, "Cool Shades", Face, 150, 2, 0x17171c, 0x8e7dff),
    item!(12, "Wink", Face, 90, 3, 0x1b1b22, 0xffffff),
    item!(13, "Surprised", Face, 60, 4, 0x1b1b22, 0xffffff),
    item!(20, "Violet Tee", Shirt, 0, 1, 0x7c5cff, 0xffffff),
    item!(21, "Mint Stripe", Shirt, 100, 2, 0x22c58b, 0xffffff),
    item!(22, "Black Hoodie", Shirt, 250, 3, 0x22222b, 0x9a99a8),
    item!(23, "Sunset Jacket", Shirt, 400, 3, 0xf2784b, 0xffd166),
    item!(24, "Sky Jersey", Shirt, 120, 2, 0x3a9bdc, 0x14131a),
    item!(30, "Blue Jeans", Pants, 0, 1, 0x3d5a98, 0x26365c),
    item!(31, "Cargo Green", Pants, 130, 2, 0x5c7a4a, 0x3f5433),
    item!(32, "Shadow Joggers", Pants, 170, 2, 0x25252e, 0x7c5cff),
    item!(33, "Desert Khakis", Pants, 90, 1, 0xb89b6a, 0x8a724a),
    item!(40, "Hero Cape", Back, 500, 1, 0xd6336c, 0x8f1f47),
    item!(41, "Trail Backpack", Back, 180, 2, 0xf59f00, 0x8a5a00),
    item!(42, "Pixel Wings", Back, 900, 3, 0xe9ecff, 0x8e7dff),
];

pub fn item(id: u32) -> Option<&'static Item> {
    ITEMS.iter().find(|i| i.id == id)
}

pub const SKIN_TONES: &[u32] = &[0xf6d3b0, 0xe8b48a, 0xc98d62, 0x9c6644, 0x6b4330, 0xf2d35e, 0x8fc4e8, 0xb7e08a];

#[derive(Debug)]
pub struct Experience {
    pub id: u32,
    pub name: &'static str,
    pub genre: &'static str,
    pub blurb: &'static str,
}

pub const GENRES: &[&str] = &["All", "Adventure", "Obby", "Racing", "Roleplay", "Tycoon"];

pub const EXPERIENCES: &[Experience] = &[
    Experience { id: 0, name: "Sky Tower Obby", genre: "Obby", blurb: "Climb floating platforms all the way above the clouds." },
    Experience { id: 1, name: "Neon Drift", genre: "Racing", blurb: "Slide through a city circuit lit up at night." },
    Experience { id: 2, name: "Pizza Town", genre: "Roleplay", blurb: "Bake, deliver and run the busiest shop on the block." },
    Experience { id: 3, name: "Crystal Caves", genre: "Adventure", blurb: "Explore glowing tunnels and find the hidden core." },
    Experience { id: 4, name: "Factory Boss", genre: "Tycoon", blurb: "Start with one conveyor and build an empire." },
    Experience { id: 5, name: "Island Escape", genre: "Adventure", blurb: "Gather, craft and sail away before the tide." },
    Experience { id: 6, name: "Lava Dash", genre: "Obby", blurb: "The floor is rising. Keep jumping." },
    Experience { id: 7, name: "Turbo Karts", genre: "Racing", blurb: "Three laps, tight corners and boost pads." },
];
