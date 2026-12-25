//! The presets of the Family tree tab: what each one offers, and what it calls it. A new preset is one more `Pack`, and
//! needs no other code unless it brings a new kind of tie or mark, which `lineage` draws.

/// What one preset of the Family tree tab offers. Every id is one of a table that is already there.
pub struct Pack {
    /// The mode in links and files: "tree", "tree-40k", "tree-free". Never changed once published.
    pub mode: &'static str,
    /// What the page calls it: "Warhammer Fantasy".
    pub label: &'static str,
    /// The tab whose themes, letterings and crests it draws with, and whose tables are looked in first: "" or "40k".
    pub base: &'static str,
    /// (frame id, label). A new tree starts with the first.
    pub frames: &'static [(&'static str, &'static str)],
    /// (icon id, label for a person).
    pub icons: &'static [(&'static str, &'static str)],
    /// (id in `lineage::TIES`, label), in the order of the list, `child` the first.
    pub ties: &'static [(&'static str, &'static str)],
    /// (id in `lineage::RANKS`, label).
    pub ranks: &'static [(&'static str, &'static str)],
    /// (id of an element of the tree's forms, its text or its placeholder): the captions that differ by preset.
    pub words: &'static [(&'static str, &'static str)],
}

pub const PACKS: &[Pack] = &[
    Pack {
        mode: "tree",
        label: "Warhammer Fantasy",
        base: "",
        frames: &[("dwarf", "Dwarf"), ("manling", "Human")],
        icons: &[("lord", "Lord"), ("thane", "Thane")],
        ties: &[("child", "Child"), ("adopted", "Adopted or fostered child"), ("natural", "Illegitimate child"), ("sworn", "Retainer or vassal"), ("successor", "Successor, not by blood"), ("spouse", "Spouse"), ("consort", "Betrothed or consort")],
        ranks: &[("head", "Head of the house or clan"), ("heir", "Heir"), ("regent", "Regent")],
        words: &[("word-group", "House or clan")],
    },
    Pack {
        mode: "tree-40k",
        label: "Warhammer 40,000",
        base: "40k",
        frames: &[("friend", "Imperial house"), ("navy", "Navy")],
        icons: &[("w40-rogue-trader", "Rogue Trader"), ("aquila", "Aquila")],
        ties: &[("child", "Child"), ("adopted", "Adopted child"), ("natural", "Illegitimate child"), ("sworn", "Retainer or sworn servant"), ("successor", "Successor, not by blood"), ("spouse", "Spouse"), ("consort", "Consort")],
        ranks: &[("head", "Head of the house or dynasty"), ("heir", "Heir"), ("regent", "Regent")],
        words: &[("word-group", "House or dynasty")],
    },
    Pack {
        mode: "tree-free",
        label: "Free-form",
        base: "",
        frames: &[("friend", "Rectangle"), ("hostile", "Diamond")],
        icons: &[("lord", "Crown"), ("skull", "Skull")],
        ties: &[("child", "Solid line"), ("adopted", "Dashed line"), ("natural", "Dotted line"), ("sworn", "Dash-dot line"), ("successor", "Line with crosses"), ("spouse", "Double line, beside"), ("consort", "Dashed line, beside")],
        ranks: &[("head", "First mark"), ("heir", "Second mark"), ("regent", "Third mark")],
        words: &[("word-group", "Group")],
    },
];

/// The preset of a mode, or none for a mode that is no tree.
pub fn pack(mode: &str) -> Option<&'static Pack> {
    PACKS.iter().find(|p| p.mode == mode)
}
