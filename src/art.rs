//! The symbol artwork. Every path is made only of absolute `Mx,y`, `Lx,y` and `Z` tokens
//! separated by single spaces: straight chisel strokes, no curves.

/// A folk's frame on the 200 x 200 canvas; `dy` shifts where the icon sits inside it. `bx` and `by`
/// are the half-width and half-height of the field a spanning icon is stretched over (see `Art`).
pub struct Frame {
    pub id: &'static str,
    pub label: &'static str,
    pub d: &'static str,
    pub dy: f64,
    pub bx: f64,
    pub by: f64,
}

/// A mark drawn around its own origin: `stroke` is cut as lines, `fill` is solid (even-odd). `span` is
/// cut as lines too, on a field from -100 to 100 each way that is stretched over the frame's own (as the
/// cross of a NATO infantry mark runs from corner to corner, whatever the frame).
pub struct Art {
    pub id: &'static str,
    pub label: &'static str,
    pub span: &'static str,
    pub stroke: &'static str,
    pub fill: &'static str,
}

const fn art(id: &'static str, label: &'static str, stroke: &'static str, fill: &'static str) -> Art {
    Art { id, label, span: "", stroke, fill }
}

pub const FRAMES: &[Frame] = &[
    Frame { id: "dwarf", label: "Dwarf", d: "M39,50 L161,50 L175,64 L175,136 L161,150 L39,150 L25,136 L25,64 Z", dy: 0.0, bx: 0.0, by: 0.0 },
    Frame { id: "manling", label: "Manling", d: "M24,36 L176,36 L176,80 L162,108 L100,170 L38,108 L24,80 Z", dy: -5.0, bx: 0.0, by: 0.0 },
    Frame { id: "elf", label: "Elf", d: "M100,28 L178,86 L100,172 L22,86 Z", dy: -4.0, bx: 0.0, by: 0.0 },
    Frame { id: "orc", label: "Orc", d: "M22,40 L178,40 L178,166 L140,136 L100,172 L60,136 L22,166 Z", dy: -6.0, bx: 0.0, by: 0.0 },
    Frame { id: "goblin", label: "Goblin", d: "M100,27 L145,72 L186,50 L152,104 L134,150 L112,168 L88,168 L66,150 L48,104 L14,50 L55,72 Z", dy: 0.0, bx: 0.0, by: 0.0 },
    Frame { id: "other", label: "Other folk", d: "M70,40 L130,40 L170,75 L170,125 L130,160 L70,160 L30,125 L30,75 Z", dy: 0.0, bx: 0.0, by: 0.0 },
];

/// Main icons, in a box 72 wide and 48 tall.
#[rustfmt::skip]
pub const ICONS: &[Art] = &[
    art("foot", "Warriors (foot)", "M-15,22 L15,-22 M15,22 L-15,-22", "M12,-21 L30,-24 L34,-12 L30,0 L6,-8 Z M-12,-21 L-30,-24 L-34,-12 L-30,0 L-6,-8 Z"),
    art("spears", "Spears / Pikes / Halberds", "", "M-22,-24 L-15.5,-11 L-19.5,-4 L-19.5,24 L-24.5,24 L-24.5,-4 L-28.5,-11 Z M0,-24 L6.5,-11 L2.5,-4 L2.5,24 L-2.5,24 L-2.5,-4 L-6.5,-11 Z M22,-24 L28.5,-11 L24.5,-4 L24.5,24 L19.5,24 L19.5,-4 L15.5,-11 Z"),
    art("bows", "Archers", "M-10,-22 L8,-12 L8,12 L-10,22 M-10,-22 L-10,22 M-26,0 L18,0 M-32,-6 L-26,0 L-32,6", "M16,-7 L30,0 L16,7 Z"),
    art("crossbows", "Crossbows", "M-31.5,-3 L0,8 L31.5,-3", "M4,-23 L4,-18 L14,-18 L26,-12 L33.5,-4.5 L30.5,-1.5 L24,-8 L13,-12 L4,-12 L4,10 L6,14 L6,24 L-6,24 L-6,14 L-4,10 L-4,-12 L-13,-12 L-24,-8 L-30.5,-1.5 L-33.5,-4.5 L-26,-12 L-14,-18 L-4,-18 L-4,-23 Z"),
    art("handguns", "Handgunners (black powder)", "", "M-13,-7 L-11,-10 L-10,-16 L-5,-16 L-3,-10 L29,-10 L29,-12 L34,-12 L34,-1 L29,-1 L29,-3 L13,-3 L13,1 L-1,1 L-4,7 L-8,2 L-14,2 L-34,17 L-34,-1 Z"),
    art("scouts", "Scouts / Rangers", "", "M-34,0 L-17,-17 L17,-17 L34,0 L17,17 L-17,17 Z M-25.5,0 L-14.5,-11 L-6,-11 L-12,-5 L-12,5 L-6,11 L-14.5,11 Z M25.5,0 L14.5,-11 L6,-11 L12,-5 L12,5 L6,11 L14.5,11 Z"),
    art("berserkers", "Berserkers (oath-sworn, fanatics)", "", "M0,-24 L4,-13 L12,-21 L11,-10 L17,-10 L17,3 L24,10 L14,24 L7,17 L0,24 L-7,17 L-14,24 L-24,10 L-17,3 L-17,-10 L-11,-10 L-12,-21 L-4,-13 Z M3,-2 L13,-7 L13,-3 L3,2 Z M-3,-2 L-13,-7 L-13,-3 L-3,2 Z M-7,6 L7,6 L5,12 L-5,12 Z"),
    art("miners", "Miners / Sappers", "M-32,20 L22,-7", "M8.8,-21.7 L24,-8 L25.8,12.3 L16,-4 Z"),
    art("cavalry", "Cavalry (horse)", "", "M-6,-24 L0,-16 L22,2 L26,8 L23,15 L16,15 L4,5 L10,24 L-24,24 L-26,8 L-20,-8 L-11,-20 Z"),
    art("beastriders", "Beast riders (wolf, boar, spider)", "", "M0,-11 L6,-13 L20,-24 L25,-8 L31,3 L20,7 L11,13 L10,24 L4,16 L0,19 L-4,16 L-10,24 L-11,13 L-20,7 L-31,3 L-25,-8 L-20,-24 L-6,-13 Z M5,-3 L17,-9 L19,-4 L9,0 Z M-5,-3 L-17,-9 L-19,-4 L-9,0 Z"),
    art("chariots", "Chariots", "", "M-9.53,-23 L9.53,-23 L23,-9.53 L23,-5 L35,0 L23,5 L23,9.53 L9.53,23 L-9.53,23 L-23,9.53 L-23,5 L-35,0 L-23,-5 L-23,-9.53 Z M4.83,2 L18,2 L18,7.46 L14.14,11.31 Z M2,4.83 L11.31,14.14 L7.45,18 L2,18 Z M-2,4.83 L-2,18 L-7.46,18 L-11.31,14.14 Z M-4.83,2 L-14.14,11.31 L-18,7.45 L-18,2 Z M-4.83,-2 L-18,-2 L-18,-7.46 L-14.14,-11.31 Z M-2,-4.83 L-11.31,-14.14 L-7.45,-18 L-2,-18 Z M2,-4.83 L2,-18 L7.46,-18 L11.31,-14.14 Z M4.83,-2 L14.14,-11.31 L18,-7.45 L18,-2 Z"),
    art("brutes", "Brutes (trolls, ogres)", "", "M-33.57,12.87 L-30.88,11.53 L-28.65,11.53 L-3.96,-3.95 L-2.26,-5.02 L-2.71,-12.62 L2.75,-8.42 L9.37,-13.07 L8.7,-21.12 L14.29,-16.65 L20.99,-21.12 L29.27,-20.22 L33.74,-11.28 L31.28,-5.02 L28.51,-3.86 L28.82,3.48 L22.87,-1.71 L15.18,0.79 L15.4,7.95 L9.37,2.58 L-26.41,16 L-27.75,17.79 L-30.43,19.13 Z"),
    art("monster", "Monster (giant, hydra, dragon)", "", "M-11,-20 L-12.68,-4.27 L-27.67,20 L-20.99,-7.73 Z M10,-24 L7.15,-5.47 L-10,24 L-1.15,-8.93 Z M31,-20 L29.32,-4.27 L14.33,20 L21.01,-7.73 Z"),
    art("flyers", "Flyers (eagles, flying machines)", "", "M0,-10 L16,-16 L35,-18 L25,-10 L34,-6 L23,-1 L29,4 L16,5 L21,12 L5,7 L0,18 L-5,7 L-21,12 L-16,5 L-29,4 L-23,-1 L-34,-6 L-25,-10 L-35,-18 L-16,-16 Z"),
    art("beasts", "Beasts / Swarms (hounds, vermin)", "", "M-9,1 L9,1 L17,10 L12,21 L4,21 L0,17 L-4,21 L-12,21 L-17,10 Z M8,-22 L13,-17 L13,-10 L8,-5 L3,-10 L3,-17 Z M-8,-22 L-13,-17 L-13,-10 L-8,-5 L-3,-10 L-3,-17 Z M22,-11 L27,-6 L27,1 L22,6 L17,1 L17,-6 Z M-22,-11 L-27,-6 L-27,1 L-22,6 L-17,1 L-17,-6 Z"),
    art("cannon", "Cannon", "", "M-28,-19 L27,-15 L27,-17.5 L34,-17.5 L34,-1.5 L27,-1.5 L27,-4 L4.8,-4 L12,3.2 L12,14.8 L3.8,23 L-7.8,23 L-16,14.8 L-16,3.2 L-8.8,-4 L-20,-4 L-28,23 L-34,23 L-26,-4 L-28,-4 L-28,-8 L-30.5,-8 L-30.5,-6.5 L-35,-6.5 L-35,-15.5 L-30.5,-15.5 L-30.5,-14 L-28,-14 Z M-5.31,1 L1.31,1 L6,5.69 L6,12.31 L1.31,17 L-5.31,17 L-10,12.31 L-10,5.69 Z M-3.24,6 L-0.76,6 L1,7.76 L1,10.24 L-0.76,12 L-3.24,12 L-5,10.24 L-5,7.76 Z"),
    art("stonethrower", "Stone thrower / Mortar", "", "M-17,-13.85 L31,10.15 L31,23 L15,23 L15,8.85 L-2.09,0.31 L8,23 L-16,23 L-5.22,-1.26 L-17,-7.15 Z M-30.19,-22.25 L-24.81,-22.25 L-21,-18.44 L-21,-13.06 L-24.81,-9.25 L-30.19,-9.25 L-34,-13.06 L-34,-18.44 Z"),
    art("boltthrower", "Bolt thrower", "", "M-34,-19 L-26,-19 L-20,-12.5 L20,-12.5 L20,-19 L35,-10 L20,-1 L20,-7.5 L4.14,-7.5 L18,23 L12,23 L0,-3.4 L-12,23 L-18,23 L-4.14,-7.5 L-20,-7.5 L-26,-1 L-34,-1 L-29,-10 Z"),
    art("volleygun", "Volley gun (organ gun)", "", "M-34,-23.5 L-24,-23.5 L-24,-22 L28,-22 L28,-23.5 L34,-23.5 L34,-12.5 L28,-12.5 L28,-14 L-24,-14 L-24,-4 L28,-4 L28,-5.5 L34,-5.5 L34,5.5 L28,5.5 L28,4 L-24,4 L-24,14 L28,14 L28,12.5 L34,12.5 L34,23.5 L28,23.5 L28,22 L-24,22 L-24,23.5 L-34,23.5 Z"),
    art("firethrower", "Fire thrower (flame cannon)", "", "M2,-24 L10,-6 L18,-14 L22,6 L14,20 L6,23 L-6,23 L-14,20 L-22,6 L-16,-10 L-9,-2 L-5,-13 Z M1,2 L8,12 L4,18 L-4,18 L-8,12 Z"),
    art("warengine", "War engine / War wagon", "", "M-28,-23 L-14,-23 L-14,-18 L-16,-18 L-16,-6 L22,-6 L34,5 L34,10 L25,10 L25,16.73 L19.73,22 L12.27,22 L7,16.73 L7,10 L-7,10 L-7,16.73 L-12.27,22 L-19.73,22 L-25,16.73 L-25,10 L-32,10 L-32,-6 L-26,-6 L-26,-18 L-28,-18 Z M-17.45,9.5 L-14.55,9.5 L-12.5,11.55 L-12.5,14.45 L-14.55,16.5 L-17.45,16.5 L-19.5,14.45 L-19.5,11.55 Z M14.55,9.5 L17.45,9.5 L19.5,11.55 L19.5,14.45 L17.45,16.5 L14.55,16.5 L12.5,14.45 L12.5,11.55 Z M-8,-2 L1,-2 L1,4 L-8,4 Z M8,-2 L17,-2 L17,4 L8,4 Z"),
    art("lord", "Lord / General", "", "M-26,22 L-32,-20 L-14,0 L0,-23 L14,0 L32,-20 L26,22 Z M-16,9 L-12,13 L-16,17 L-20,13 Z M0,9 L4,13 L0,17 L-4,13 Z M16,9 L20,13 L16,17 L12,13 Z"),
    art("hero", "Hero / Champion", "", "M0,-24 L5.5,-15 L6,6 L20,6 L20,11.5 L3,11.5 L3,17 L6,20.5 L3,24 L-3,24 L-6,20.5 L-3,17 L-3,11.5 L-20,11.5 L-20,6 L-6,6 L-5.5,-15 Z"),
    art("wizard", "Wizard / Shaman", "", "M9,-24 L5,-10 L16,14 L26,14 L34,19 L26,23 L-26,23 L-34,19 L-26,14 L-16,14 L-3,-14 Z M0,-4 L2.5,0.5 L7,3 L2.5,5.5 L0,10 L-2.5,5.5 L-7,3 L-2.5,0.5 Z"),
    art("priest", "Priest / Loremaster", "", "M2,-12 L10,-20 L34,-20 L34,12 L10,12 L2,20 Z M9,-12 L29,-12 L29,-7 L9,-7 Z M9,-1 L29,-1 L29,4 L9,4 Z M-2,-12 L-10,-20 L-34,-20 L-34,12 L-10,12 L-2,20 Z M-9,-12 L-29,-12 L-29,-7 L-9,-7 Z M-9,-1 L-29,-1 L-29,4 L-9,4 Z"),
    art("smith", "Runesmith / Engineer", "", "M-32,-17 L-12,-20 L32,-20 L32,-11 L14,-7 L11,3 L24,14 L24,20 L12,20 L8,15 L-2,15 L-6,20 L-18,20 L-18,14 L-5,3 L-8,-7 L-32,-15 Z"),
    art("baggage", "Baggage train (ale & victuals)", "", "M-32,-13 L-17,-21 L17,-21 L32,-13 L32,13 L17,21 L-17,21 L-32,13 Z M12.5,-16 L17.5,-16 L17.5,16 L12.5,16 Z M-12.5,-16 L-17.5,-16 L-17.5,16 L-12.5,16 Z M-3.5,-3.5 L3.5,-3.5 L3.5,3.5 L-3.5,3.5 Z"),
    art("garrison", "Garrison / Hold / Watchtower", "", "M6,-23 L6,-15 L14,-15 L14,-23 L26,-23 L26,-9 L19,-4 L19,15 L26,19 L26,23 L6,23 L6,7 L0,1 L-6,7 L-6,23 L-26,23 L-26,19 L-19,15 L-19,-4 L-26,-9 L-26,-23 L-14,-23 L-14,-15 L-6,-15 L-6,-23 Z"),
    art("ship", "Ship / River barge", "", "M-2,-23 L2,-23 L2,-19 L20,-19 L20,3 L2,3 L2,10 L25,10 L34,1 L30,13 L20,21 L-20,21 L-30,13 L-34,1 L-25,10 L-2,10 L-2,3 L-20,3 L-20,-19 L-2,-19 Z"),
];

/// Marks for the slot above the icon (arms), in a box 32 wide and 14 tall.
#[rustfmt::skip]
pub const MOD1: &[Art] = &[
    art("shields", "Shields", "", "M8,-7 L8,-1 L5,3 L0,7 L-5,3 L-8,-1 L-8,-7 Z"),
    art("greatweapons", "Great weapons", "", "M-16,-2 L5,-2 L5,-7 L16,-7 L16,7 L5,7 L5,2 L-16,2 Z"),
    art("paired", "Paired weapons", "M-14,5.2 L14,-5.2 M14,5.2 L-14,-5.2 M-9.2,0.6 L-6.8,5.2 M9.2,0.6 L6.8,5.2", ""),
    art("polearms", "Spears / Lances", "", "M-11,-7 L-6.5,1 L-9.25,3.5 L-9.25,7 L-12.75,7 L-12.75,3.5 L-15.5,1 Z M0,-7 L4.5,1 L1.75,3.5 L1.75,7 L-1.75,7 L-1.75,3.5 L-4.5,1 Z M11,-7 L15.5,1 L12.75,3.5 L12.75,7 L9.25,7 L9.25,3.5 L6.5,1 Z"),
    art("missiles", "Missile weapons", "", "M-16,-6 L-11,-6 L-6.5,-1.5 L7,-1.5 L7,-6.5 L16,0 L7,6.5 L7,1.5 L-6.5,1.5 L-11,6 L-16,6 L-11.5,0 Z"),
    art("blackpowder", "Black powder", "M0,-3.5 L5,-5 L9,-3", "M-6.49,-5 L-1.51,-5 L2,-1.49 L2,3.49 L-1.51,7 L-6.49,7 L-10,3.49 L-10,-1.49 Z M12.5,-4.5 L15.5,-1.5 L12.5,1.5 L9.5,-1.5 Z"),
    art("runic", "Rune weapons / Magic", "", "M0,-7 L2.5,-2.5 L14,0 L2.5,2.5 L0,7 L-2.5,2.5 L-14,0 L-2.5,-2.5 Z"),
];

/// Marks for the slot below the icon (quality), same box.
#[rustfmt::skip]
pub const MOD2: &[Art] = &[
    art("veteran", "Veteran", "", "M-12,-2 L0,-7 L12,-2 L12,1 L0,-4 L-12,1 Z M-12,4 L0,-1 L12,4 L12,7 L0,2 L-12,7 Z"),
    art("elite", "Elite / Guard", "", "M-13,7 L-15,-7 L-7,0 L0,-7 L7,0 L15,-7 L13,7 Z"),
    art("levy", "Levy / Militia", "", "M-16,-1.5 L0,-1.5 L0,-7 L16,-7 L16,-4.25 L3.5,-4.25 L3.5,-1.5 L16,-1.5 L16,1.5 L3.5,1.5 L3.5,4.25 L16,4.25 L16,7 L0,7 L0,1.5 L-16,1.5 Z"),
    art("heavy", "Heavy (armoured)", "", "M-14,-5 L14,-5 L16,-3 L16,3 L14,5 L-14,5 L-16,3 L-16,-3 Z"),
    art("light", "Light / Skirmish", "", "M-11,-4 L-7,0 L-11,4 L-15,0 Z M0,-4 L4,0 L0,4 L-4,0 Z M11,-4 L15,0 L11,4 L7,0 Z"),
    art("mounted", "Mounted", "", "M-11,7 L-11,-3 L-7,-7 L7,-7 L11,-3 L11,7 L7,7 L7,-1 L4.5,-3.5 L-4.5,-3.5 L-7,-1 L-7,7 Z"),
    art("flying", "Flying", "", "M0,-3 L7,-6 L16,-7 L11,-2 L13,1 L7,1.5 L8,5 L0,6 L-8,5 L-7,1.5 L-13,1 L-11,-2 L-16,-7 L-7,-6 Z"),
    art("tunnelling", "Tunnelling", "", "M-4,-7 L4,-7 L4,-1 L11,-1 L0,7 L-11,-1 L-4,-1 Z"),
    art("frenzied", "Frenzied", "", "M-16,-2 L3,-7 L-1,-1 L16,2 L-3,7 L1,1 Z"),
];

/// Letters on a grid 4 wide and 6 tall; y = 0 is the top of a capital.
#[rustfmt::skip]
pub const FONT: &[(char, &str)] = &[
    ('A', "M0,6 L0,2 L2,0 L4,2 L4,6 M0,4 L4,4"),
    ('B', "M0,0 L3,0 L4,1 L4,2 L3,3 L4,4 L4,5 L3,6 L0,6 Z M0,3 L3,3"),
    ('C', "M4,1 L3,0 L1,0 L0,1 L0,5 L1,6 L3,6 L4,5"),
    ('D', "M0,0 L3,0 L4,1 L4,5 L3,6 L0,6 Z"),
    ('E', "M4,0 L0,0 L0,6 L4,6 M0,3 L3,3"),
    ('F', "M4,0 L0,0 L0,6 M0,3 L3,3"),
    ('G', "M4,1 L3,0 L1,0 L0,1 L0,5 L1,6 L3,6 L4,5 L4,3 L2,3"),
    ('H', "M0,0 L0,6 M4,0 L4,6 M0,3 L4,3"),
    ('I', "M1,0 L3,0 M2,0 L2,6 M1,6 L3,6"),
    ('J', "M4,0 L4,5 L3,6 L1,6 L0,5 L0,4"),
    ('K', "M0,0 L0,6 M4,0 L0.4,3 L4,6"),
    ('L', "M0,0 L0,6 L4,6"),
    ('M', "M0,6 L0,0 L2,3 L4,0 L4,6"),
    ('N', "M0,6 L0,0 L4,6 L4,0"),
    ('O', "M1,0 L3,0 L4,1 L4,5 L3,6 L1,6 L0,5 L0,1 Z"),
    ('P', "M0,6 L0,0 L3,0 L4,1 L4,2 L3,3 L0,3"),
    ('Q', "M1,0 L3,0 L4,1 L4,5 L3,6 L1,6 L0,5 L0,1 Z M2.4,4.4 L4,6"),
    ('R', "M0,6 L0,0 L3,0 L4,1 L4,2 L3,3 L0,3 M2,3 L4,6"),
    ('S', "M4,1 L3,0 L1,0 L0,1 L0,2 L1,3 L3,3 L4,4 L4,5 L3,6 L1,6 L0,5"),
    ('T', "M0,0 L4,0 M2,0 L2,6"),
    ('U', "M0,0 L0,5 L1,6 L3,6 L4,5 L4,0"),
    ('V', "M0,0 L2,6 L4,0"),
    ('W', "M0,0 L1,6 L2,3 L3,6 L4,0"),
    ('X', "M0,0 L4,6 M4,0 L0,6"),
    ('Y', "M0,0 L2,3 L4,0 M2,3 L2,6"),
    ('Z', "M0,0 L4,0 L0,6 L4,6"),
    ('0', "M2,0 L4,1.5 L4,4.5 L2,6 L0,4.5 L0,1.5 Z"),
    ('1', "M1,1 L2,0 L2,6 M1,6 L3,6"),
    ('2', "M0,1 L1,0 L3,0 L4,1 L4,2 L0,6 L4,6"),
    ('3', "M0,1 L1,0 L3,0 L4,1 L4,2 L3,3 L4,4 L4,5 L3,6 L1,6 L0,5 M1.5,3 L3,3"),
    ('4', "M3,6 L3,0 L0,4 L4,4"),
    ('5', "M4,0 L0,0 L0,3 L3,3 L4,4 L4,5 L3,6 L0,6"),
    ('6', "M4,1 L3,0 L1,0 L0,1 L0,5 L1,6 L3,6 L4,5 L4,4 L3,3 L0,3"),
    ('7', "M0,0 L4,0 L1.5,6"),
    ('8', "M1,0 L3,0 L4,1 L4,2 L3,3 L4,4 L4,5 L3,6 L1,6 L0,5 L0,4 L1,3 L0,2 L0,1 Z M1,3 L3,3"),
    ('9', "M0,5 L1,6 L3,6 L4,5 L4,1 L3,0 L1,0 L0,1 L0,2 L1,3 L4,3"),
    ('.', "M1.8,5.2 L2.2,5.2 L2.2,5.6 L1.8,5.6 Z"),
    (',', "M1.8,4.2 L2.2,4.2 L2.2,4.6 L1.8,4.6 Z M2.2,4.6 L1.2,6"),
    ('-', "M0.8,3 L3.2,3"),
    ('+', "M0.8,3 L3.2,3 M2,1.8 L2,4.2"),
    ('/', "M0.5,6 L3.5,0"),
    ('(', "M3,0 L1.5,1.5 L1.5,4.5 L3,6"),
    (')', "M1,0 L2.5,1.5 L2.5,4.5 L1,6"),
    ('\'', "M2,0 L2,1.8"),
    (':', "M1.8,1.6 L2.2,1.6 L2.2,2 L1.8,2 Z M1.8,5.2 L2.2,5.2 L2.2,5.6 L1.8,5.6 Z"),
    ('!', "M2,0 L2,3.8 M1.8,5.2 L2.2,5.2 L2.2,5.6 L1.8,5.6 Z"),
    ('?', "M0,1 L1,0 L3,0 L4,1 L4,2 L2,3.4 L2,4 M1.8,5.2 L2.2,5.2 L2.2,5.6 L1.8,5.6 Z"),
    ('&', "M4,6 L1,2 L1,1 L2,0 L3,1 L3,2 L0,4 L0,5 L1,6 L2,6 L4,4"),
    ('"', "M1.2,0 L1.2,1.8 M2.8,0 L2.8,1.8"),
    (';', "M1.8,1.6 L2.2,1.6 L2.2,2 L1.8,2 Z M1.8,4.2 L2.2,4.2 L2.2,4.6 L1.8,4.6 Z M2.2,4.6 L1.2,6"),
    ('#', "M1.4,0.5 L1,5.5 M3,0.5 L2.6,5.5 M0.2,2.2 L3.8,2.2 M0.2,3.8 L3.8,3.8"),
    ('%', "M4,0 L0,6 M0.4,0.4 L1.4,0.4 L1.4,1.6 L0.4,1.6 Z M2.6,4.4 L3.6,4.4 L3.6,5.6 L2.6,5.6 Z"),
    ('*', "M2,1.2 L2,4.8 M0.4,2.1 L3.6,3.9 M0.4,3.9 L3.6,2.1"),
    ('=', "M0.8,2.2 L3.2,2.2 M0.8,3.8 L3.2,3.8"),
    ('±', "M0.8,2.2 L3.2,2.2 M2,1 L2,3.4 M0.8,4.8 L3.2,4.8"),
];
