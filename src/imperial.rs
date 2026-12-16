//! The Warhammer 40,000 mode: an Imperial Guard order of battle, after the unit roles of the Astra
//! Militarum. NATO frames and icons for the military looks, frames by service and pictograms for the
//! grimdark ones, and the looks themselves. Paths follow the rules in `art`.

use crate::art::{Art, Frame};

const fn a(id: &'static str, label: &'static str, span: &'static str, stroke: &'static str, fill: &'static str) -> Art {
    Art { id, label, span, stroke, fill }
}

/// The NATO APP-6 frames, in the order of `STANDINGS`: the standing, not the service, picks the frame.
#[rustfmt::skip]
pub const APP6: &[Frame] = &[
    Frame { id: "friend", label: "Friend", d: "M25,50 L175,50 L175,150 L25,150 Z", dy: 0.0, bx: 75.0, by: 50.0 },
    Frame { id: "hostile", label: "Hostile", d: "M100,28 L172,100 L100,172 L28,100 Z", dy: 0.0, bx: 36.0, by: 36.0 },
    Frame { id: "neutral", label: "Neutral", d: "M45,45 L155,45 L155,155 L45,155 Z", dy: 0.0, bx: 55.0, by: 55.0 },
    Frame { id: "unknown", label: "Unknown", d: "M58,58 L63.23,48.69 L70.49,40.86 L79.38,34.94 L89.4,31.25 L100,30 L110.6,31.25 L120.62,34.94 L129.51,40.86 L136.77,48.69 L142,58 L151.31,63.23 L159.14,70.49 L165.06,79.38 L168.75,89.4 L170,100 L168.75,110.6 L165.06,120.62 L159.14,129.51 L151.31,136.77 L142,142 L136.77,151.31 L129.51,159.14 L120.62,165.06 L110.6,168.75 L100,170 L89.4,168.75 L79.38,165.06 L70.49,159.14 L63.23,151.31 L58,142 L48.69,136.77 L40.86,129.51 L34.94,120.62 L31.25,110.6 L30,100 L31.25,89.4 L34.94,79.38 L40.86,70.49 L48.69,63.23 Z", dy: 0.0, bx: 42.0, by: 42.0 },
];

/// Frames by service, for the Imperial looks.
#[rustfmt::skip]
pub const SERVICES: &[Frame] = &[
    Frame { id: "guard", label: "Astra Militarum (Imperial Guard)", d: "M37,45 L163,45 L163,56 L175,56 L175,144 L163,144 L163,155 L37,155 L37,144 L25,144 L25,56 L37,56 Z", dy: 0.0, bx: 62.5, by: 54.5 },
    Frame { id: "tempestus", label: "Militarum Tempestus (Scions)", d: "M34,40 L166,40 L174,48 L174,130 L100,160 L26,130 L26,48 Z", dy: -4.0, bx: 61.5, by: 39.0 },
    Frame { id: "auxilla", label: "Militarum Auxilla (Ogryns, Ratlings)", d: "M46,48 L154,48 L182,100 L154,152 L46,152 L18,100 Z", dy: 0.0, bx: 54.0, by: 51.5 },
    Frame { id: "prefectus", label: "Officio Prefectus (Commissariat)", d: "M100,28 L176,54 L176,66 L166,154 L34,154 L24,66 L24,54 Z", dy: 6.0, bx: 66.0, by: 47.5 },
    Frame { id: "ministorum", label: "Adeptus Ministorum (priests)", d: "M100,15 L113.07,20.09 L125.29,26.96 L136.43,35.49 L146.25,45.5 L154.57,56.79 L161.22,69.14 L166.06,82.3 L169.01,96.01 L170,110 L170,165 L30,165 L30,110 L30.99,96.01 L33.94,82.3 L38.78,69.14 L45.43,56.79 L53.75,45.5 L63.57,35.49 L74.71,26.96 L86.93,20.09 Z", dy: 14.0, bx: 62.0, by: 41.5 },
    Frame { id: "mechanicus", label: "Adeptus Mechanicus (Enginseers, Skitarii)", d: "M90.6,40.74 L90.6,28.62 L109.4,28.62 L109.4,40.74 L115.53,42.04 L121.49,43.98 L127.55,33.48 L143.83,42.88 L137.77,53.38 L142.43,57.57 L146.62,62.23 L157.12,56.17 L166.52,72.45 L156.02,78.51 L157.96,84.47 L159.26,90.6 L171.38,90.6 L171.38,109.4 L159.26,109.4 L157.96,115.53 L156.02,121.49 L166.52,127.55 L157.12,143.83 L146.62,137.77 L142.43,142.43 L137.77,146.62 L143.83,157.12 L127.55,166.52 L121.49,156.02 L115.53,157.96 L109.4,159.26 L109.4,171.38 L90.6,171.38 L90.6,159.26 L84.47,157.96 L78.51,156.02 L72.45,166.52 L56.17,157.12 L62.23,146.62 L57.57,142.43 L53.38,137.77 L42.88,143.83 L33.48,127.55 L43.98,121.49 L42.04,115.53 L40.74,109.4 L28.62,109.4 L28.62,90.6 L40.74,90.6 L42.04,84.47 L43.98,78.51 L33.48,72.45 L42.88,56.17 L53.38,62.23 L57.57,57.57 L62.23,53.38 L56.17,42.88 L72.45,33.48 L78.51,43.98 L84.47,42.04 Z", dy: 0.0, bx: 42.0, by: 42.0 },
    Frame { id: "telepathica", label: "Astra Telepathica (psykers, astropaths)", d: "M17,100 L24.1,82.94 L34.66,67.78 L48.2,55.21 L64.1,45.8 L81.63,39.97 L100,38 L118.37,39.97 L135.9,45.8 L151.8,55.21 L165.34,67.78 L175.9,82.94 L183,100 L175.9,117.06 L165.34,132.22 L151.8,144.79 L135.9,154.2 L118.37,160.03 L100,162 L81.63,160.03 L64.1,154.2 L48.2,144.79 L34.66,132.22 L24.1,117.06 Z", dy: 0.0, bx: 53.0, by: 43.5 },
    Frame { id: "navy", label: "Imperial Navy (Aeronautica, fleet)", d: "M42,44 L158,44 L158,66 L182,126 L158,116 L158,156 L42,156 L42,116 L18,126 L42,66 Z", dy: 0.0, bx: 57.5, by: 55.5 },
    Frame { id: "munitorum", label: "Departmento Munitorum (supply, labour)", d: "M25,45 L151,45 L156,64 L175,68 L175,155 L25,155 Z", dy: 0.0, bx: 51.5, by: 51.5 },
    Frame { id: "sororitas", label: "Adepta Sororitas (Hospitallers, Dialogus)", d: "M28,46 L54,38 L74,48 L100,25 L126,48 L146,38 L172,46 L172,104 L152,142 L100,174 L48,142 L28,104 Z", dy: 2.0, bx: 51.0, by: 40.5 },
    Frame { id: "astartes", label: "Adeptus Astartes (Space Marines)", d: "M22,108 L24.66,90.64 L32.45,74.46 L44.85,60.57 L61,49.91 L79.81,43.21 L100,40.92 L120.19,43.21 L139,49.91 L155.15,60.57 L167.55,74.46 L175.34,90.64 L178,108 L178,136 L183,136 L183,160 L17,160 L17,136 L22,136 Z", dy: 8.0, bx: 55.5, by: 47.0 },
    Frame { id: "inquisition", label: "Inquisition", d: "M66,25 L134,25 L170,61 L170,139 L134,175 L66,175 L30,139 L30,61 Z", dy: 0.0, bx: 55.0, by: 53.5 },
    Frame { id: "pdf", label: "Planetary Defence Force, militia", d: "M163,48 L167.5,49.21 L170.79,52.5 L172,57 L172,143 L170.79,147.5 L167.5,150.79 L163,152 L37,152 L32.5,150.79 L29.21,147.5 L28,143 L28,57 L29.21,52.5 L32.5,49.21 L37,48 Z", dy: 0.0, bx: 67.5, by: 50.5 },
    Frame { id: "xenos", label: "Xenos", d: "M43.74,52 L61.2,38 L76.72,50 L98.06,30 L115.52,46 L148.5,30 L144.62,54 L175.66,66 L158.2,88 L181.48,116 L158.2,122 L165.96,158 L134.92,146 L111.64,170 L96.12,152 L63.14,166 L59.26,142 L24.34,140 L39.86,114 L18.52,90 L39.86,80 L28.22,58 Z", dy: 0.0, bx: 57.0, by: 41.0 },
    Frame { id: "chaos", label: "Heretics and the Archenemy", d: "M94,50 L94,40 L87,44 L100,26 L113,44 L106,40 L106,50 L120.66,50.11 L131.11,60.4 L142.43,49.09 L134.65,46.97 L156.57,43.43 L153.03,65.35 L150.91,57.57 L139.6,68.89 L146.19,80.87 L150,94 L168,94 L164,87 L182,100 L164,113 L168,106 L150,106 L146.19,119.13 L139.6,131.11 L150.91,142.43 L153.03,134.65 L156.57,156.57 L134.65,153.03 L142.43,150.91 L131.11,139.6 L120.66,149.89 L106,150 L106,160 L113,156 L100,174 L87,156 L94,160 L94,150 L79.34,149.89 L68.89,139.6 L57.57,150.91 L65.35,153.03 L43.43,156.57 L46.97,134.65 L49.09,142.43 L60.4,131.11 L53.81,119.13 L50,106 L32,106 L36,113 L18,100 L36,87 L32,94 L50,94 L53.81,80.87 L60.4,68.89 L49.09,57.57 L46.97,65.35 L43.43,43.43 L65.35,46.97 L57.57,49.09 L68.89,60.4 L79.34,50.11 Z", dy: 0.0, bx: 39.5, by: 39.5 },
];

#[rustfmt::skip]
pub const ICONS: &[Art] = &[
    a("infantry", "Infantry (line, rifle, shock troops)", "M-100,-100 L100,100 M100,-100 L-100,100", "", ""),
    a("mechinf", "Mechanised infantry (Chimera, Taurox)", "M-100,-100 L100,100 M100,-100 L-100,100 M50.67,-34 L59.34,-31.41 L66.69,-24.04 L71.61,-13.01 L73.33,0 L71.61,13.01 L66.69,24.04 L59.34,31.41 L50.67,34 L-50.67,34 L-59.34,31.41 L-66.69,24.04 L-71.61,13.01 L-73.33,0 L-71.61,-13.01 L-66.69,-24.04 L-59.34,-31.41 L-50.67,-34 Z", "", ""),
    a("recon", "Reconnaissance (scouts)", "M-100,100 L100,-100", "", ""),
    a("armouredrecon", "Armoured reconnaissance (Salamander, Tauros)", "M-100,100 L100,-100 M50.67,-34 L59.34,-31.41 L66.69,-24.04 L71.61,-13.01 L73.33,0 L71.61,13.01 L66.69,24.04 L59.34,31.41 L50.67,34 L-50.67,34 L-59.34,31.41 L-66.69,24.04 L-71.61,13.01 L-73.33,0 L-71.61,-13.01 L-66.69,-24.04 L-59.34,-31.41 L-50.67,-34 Z", "", ""),
    a("roughriders", "Rough Riders, Death Riders (cavalry)", "", "M-28,21.5 L-22,-10", "M-13,24 L-11,10 L-14,6 L-9,2 L-11,-3 L-5,-6 L-5,-10 L-1,-15 L1,-24 L6,-16 L12,-14 L21,-6 L31,4 L33,10 L29,14 L21,12 L13,8 L7,12 L5,24 Z M10,-8 L15,-7 L12,-4 Z M-23.5,-7 L-35,-3 L-24.5,0 Z M-24.46,-10.47 L-25.86,-13.79 L-19.57,-22.77 L-17.02,-12.11 L-19.54,-9.53 Z"),
    a("sentinel", "Sentinel walkers", "", "M-4,-4 L9,7 L-1,19.5 M-16,-4 L-3,7 L-13,19.5", "M-20,-24 L6,-24 L14,-18 L16,-12 L28,-12 L28,-14 L34,-14 L34,-5 L28,-5 L28,-7 L14,-7 L10,-2 L-20,-2 L-24,-12 Z M0,-20 L6,-20 L11,-14 L0,-14 Z M-7,18 L6,18 L9,24 L-9,24 Z M-20,18 L-11,18 L-11,24 L-23,24 Z"),
    a("sniper", "Snipers (long-las, Ratlings)", "", "M15.69,3.12 L13.3,8.89 L8.89,13.3 L3.12,15.69 L-3.12,15.69 L-8.89,13.3 L-13.3,8.89 L-15.69,3.12 L-15.69,-3.12 L-13.3,-8.89 L-8.89,-13.3 L-3.12,-15.69 L3.12,-15.69 L8.89,-13.3 L13.3,-8.89 L15.69,-3.12 Z M0,-21.5 L0,-6 M0,6 L0,21.5 M-31,0 L-6,0 M6,0 L31,0", "M0,-3 L3,0 L0,3 L-3,0 Z"),
    a("flamer", "Special weapons (flamers, melta, plasma)", "", "", "M0,23 L-12,22 L-20.4,16 L-24,7 L-22.8,-3 L-19.2,-14 L-12,-7 L-7.2,-14 L0,-20 L3.6,-24 L7.2,-15 L10.8,-9 L15.6,-14 L20.4,-18 L22.8,-8 L24,3 L21.6,13 L14.4,20 Z M0,19 L-8.4,16 L-10.8,9 L-8.4,2 L-2.4,-6 L1.2,1 L4.8,-2 L8.4,6 L8.4,14 L4.8,18 Z"),
    a("heavyweapons", "Heavy weapons teams (fire support)", "", "M-4,-10 L-24,21.5 M-4,-10 L16,21.5 M-4,-10 L-4,21.5", "M-30,-21 L-8,-21 L-8,-18 L28,-18 L28,-20 L35,-20 L35,-10 L28,-10 L28,-12 L-8,-12 L-8,-8 L-18,-8 L-20,-3 L-26,-3 L-26,-9 L-30,-9 Z"),
    a("antitank", "Anti-tank teams (lascannon, missile)", "M-100,100 L0,-100 L100,100", "", ""),
    a("mortar", "Mortars", "", "M0,8 L2.82,8.64 L5.08,10.45 L6.34,13.05 L6.34,15.95 L5.08,18.55 L2.82,20.36 L0,21 L-2.82,20.36 L-5.08,18.55 L-6.34,15.95 L-6.34,13.05 L-5.08,10.45 L-2.82,8.64 Z M0,8 L0,-19 M-10,-10 L0,-20 L10,-10", ""),
    a("armour", "Armour (Leman Russ)", "M50.67,-34 L59.34,-31.41 L66.69,-24.04 L71.61,-13.01 L73.33,0 L71.61,13.01 L66.69,24.04 L59.34,31.41 L50.67,34 L-50.67,34 L-59.34,31.41 L-66.69,24.04 L-71.61,13.01 L-73.33,0 L-71.61,-13.01 L-66.69,-24.04 L-59.34,-31.41 L-50.67,-34 Z", "", ""),
    a("heavyarmour", "Super-heavy armour (Baneblade, Shadowsword)", "M58.67,-40 L68.87,-36.96 L77.52,-28.28 L83.3,-15.31 L85.33,0 L83.3,15.31 L77.52,28.28 L68.87,36.96 L58.67,40 L-58.67,40 L-68.87,36.96 L-77.52,28.28 L-83.3,15.31 L-85.33,0 L-83.3,-15.31 L-77.52,-28.28 L-68.87,-36.96 L-58.67,-40 Z M50.67,-16 L54.75,-14.78 L58.21,-11.31 L60.52,-6.12 L61.33,0 L60.52,6.12 L58.21,11.31 L54.75,14.78 L50.67,16 L-50.67,16 L-54.75,14.78 L-58.21,11.31 L-60.52,6.12 L-61.33,0 L-60.52,-6.12 L-58.21,-11.31 L-54.75,-14.78 L-50.67,-16 Z", "", ""),
    a("tankdestroyer", "Tank destroyers (Destroyer)", "M50.67,-34 L59.34,-31.41 L66.69,-24.04 L71.61,-13.01 L73.33,0 L71.61,13.01 L66.69,24.04 L59.34,31.41 L50.67,34 L-50.67,34 L-59.34,31.41 L-66.69,24.04 L-71.61,13.01 L-73.33,0 L-71.61,-13.01 L-66.69,-24.04 L-59.34,-31.41 L-50.67,-34 Z M-100,100 L0,-100 L100,100", "", ""),
    a("flametank", "Flame tanks (Hellhound)", "M50.67,-34 L59.34,-31.41 L66.69,-24.04 L71.61,-13.01 L73.33,0 L71.61,13.01 L66.69,24.04 L59.34,31.41 L50.67,34 L-50.67,34 L-59.34,31.41 L-66.69,24.04 L-71.61,13.01 L-73.33,0 L-71.61,-13.01 L-66.69,-24.04 L-59.34,-31.41 L-50.67,-34 Z", "", "M1,-8 L4,-3 L6,-5 L7.5,0 L6,5 L2.5,8 L-2.5,8 L-6,5 L-7.5,0 L-5,-4 L-3,-1 L-1.5,-5 Z"),
    a("artillery", "Field artillery (ordnance batteries)", "", "", "M8,0 L7.39,3.06 L5.66,5.66 L3.06,7.39 L0,8 L-3.06,7.39 L-5.66,5.66 L-7.39,3.06 L-8,0 L-7.39,-3.06 L-5.66,-5.66 L-3.06,-7.39 L0,-8 L3.06,-7.39 L5.66,-5.66 L7.39,-3.06 Z"),
    a("spartillery", "Self-propelled artillery (Basilisk)", "M50.67,-34 L59.34,-31.41 L66.69,-24.04 L71.61,-13.01 L73.33,0 L71.61,13.01 L66.69,24.04 L59.34,31.41 L50.67,34 L-50.67,34 L-59.34,31.41 L-66.69,24.04 L-71.61,13.01 L-73.33,0 L-71.61,-13.01 L-66.69,-24.04 L-59.34,-31.41 L-50.67,-34 Z", "", "M7.5,0 L6.93,2.87 L5.3,5.3 L2.87,6.93 L0,7.5 L-2.87,6.93 L-5.3,5.3 L-6.93,2.87 L-7.5,0 L-6.93,-2.87 L-5.3,-5.3 L-2.87,-6.93 L0,-7.5 L2.87,-6.93 L5.3,-5.3 L6.93,-2.87 Z"),
    a("spmortar", "Heavy mortars, self-propelled (Griffon, Wyvern)", "M50.67,-34 L59.34,-31.41 L66.69,-24.04 L71.61,-13.01 L73.33,0 L71.61,13.01 L66.69,24.04 L59.34,31.41 L50.67,34 L-50.67,34 L-59.34,31.41 L-66.69,24.04 L-71.61,13.01 L-73.33,0 L-71.61,-13.01 L-66.69,-24.04 L-59.34,-31.41 L-50.67,-34 Z", "M0,8 L2.82,8.64 L5.08,10.45 L6.34,13.05 L6.34,15.95 L5.08,18.55 L2.82,20.36 L0,21 L-2.82,20.36 L-5.08,18.55 L-6.34,15.95 L-6.34,13.05 L-5.08,10.45 L-2.82,8.64 Z M0,8 L0,-19 M-10,-10 L0,-20 L10,-10", ""),
    a("rocket", "Rocket artillery (Manticore, Deathstrike)", "", "M-13,-7 L0,-20 L13,-7", "M8.5,9 L7.85,12.25 L6.01,15.01 L3.25,16.85 L0,17.5 L-3.25,16.85 L-6.01,15.01 L-7.85,12.25 L-8.5,9 L-7.85,5.75 L-6.01,2.99 L-3.25,1.15 L0,0.5 L3.25,1.15 L6.01,2.99 L7.85,5.75 Z"),
    a("airdefence", "Air defence (Hydra, flak)", "M-100,100 L-98.77,90.61 L-95.11,81.46 L-89.1,72.76 L-80.9,64.73 L-70.71,57.57 L-58.78,51.46 L-45.4,46.54 L-30.9,42.94 L-15.64,40.74 L0,40 L15.64,40.74 L30.9,42.94 L45.4,46.54 L58.78,51.46 L70.71,57.57 L80.9,64.73 L89.1,72.76 L95.11,81.46 L98.77,90.61 L100,100", "", ""),
    a("observer", "Forward observers, artillery spotters", "M0,-19.5 L26,19 L-26,19 Z", "", "M5.2,5 L4.69,7.26 L3.24,9.07 L1.16,10.07 L-1.16,10.07 L-3.24,9.07 L-4.69,7.26 L-5.2,5 L-4.69,2.74 L-3.24,0.93 L-1.16,-0.07 L1.16,-0.07 L3.24,0.93 L4.69,2.74 Z"),
    a("engineer", "Combat engineers, sappers", "", "M-24,11 L-24,-9 L24,-9 L24,11 M0,-9 L0,11", ""),
    a("signals", "Signals, vox", "M-100,-100 L0,14 L0,-14 L100,100", "", ""),
    a("intelligence", "Intelligence", "", "M-17,12 L-17,-12 L-13,-12 L-8,0 L-3,-12 L1,-12 L1,12 M7,-12 L17,-12 M12,-12 L12,12 M7,12 L17,12", ""),
    a("liaison", "Liaison officers", "", "M-18,-12 L-18,12 L-3,12 M7,-12 L14,-12 L19,-7 L19,7 L14,12 L7,12 L2,7 L2,-7 Z", ""),
    a("mp", "Provosts, military police", "", "M-19,12 L-19,-12 L-15,-12 L-10,0 L-5,-12 L-1,-12 L-1,12 M5,12 L5,-12 L16,-12 L21,-7 L21,-3 L16,2 L5,2", ""),
    a("personnel", "Personnel, adjutants", "", "M-19,12 L-19,-12 L-8,-12 L-3,-7 L-3,-3 L-8,2 L-19,2 M19,-8 L15,-12 L7,-12 L3,-8 L3,-4 L7,0 L15,0 L19,4 L19,8 L15,12 L7,12 L3,8", ""),
    a("logistics", "Logistics officers", "", "M-28,-12 L-28,12 L-13,12 M-3,-12 L3,-12 L6,-8 L6,8 L3,12 L-3,12 L-6,8 L-6,-8 Z M28,-8 L24.75,-12 L18.25,-12 L15,-8 L15,8 L18.25,12 L24.75,12 L28,8 L28,0 L21.5,0", ""),
    a("aquila", "High command, General Staff (aquila)", "", "", "M0,-10 L3,-16 L6,-21 L10,-24 L14,-23 L18,-20 L13,-19 L10,-17 L8,-12 L14,-12 L23,-16 L36,-23 L33,-15 L36,-14 L31,-7 L34,-6 L27,0 L29,2 L21,7 L22,10 L13,11 L8,10 L7,15 L10,22 L4,19 L0,24 L-4,19 L-10,22 L-7,15 L-8,10 L-13,11 L-22,10 L-21,7 L-29,2 L-27,0 L-34,-6 L-31,-7 L-36,-14 L-33,-15 L-36,-23 L-23,-16 L-14,-12 L-8,-12 L-10,-17 L-13,-19 L-18,-20 L-14,-23 L-10,-24 L-6,-21 L-3,-16 Z"),
    a("commissar", "Commissars (Officio Prefectus)", "", "", "M0,-23 L24,-23 L33,-20 L35,-16 L23,-2 L23,8 L0,8 L-23,8 L-23,-2 L-35,-16 L-33,-20 L-24,-23 Z M0,11 L26,11 L32,15 L25,20 L12,23 L0,23.5 L-12,23 L-25,20 L-32,15 L-26,11 Z M0,-18 L3,-14 L12,-16 L8,-10 L3,-9 L0,-5 L-3,-9 L-8,-10 L-12,-16 L-3,-14 Z M-20,1 L20,1 L20,4 L-20,4 Z"),
    a("priest", "Ministorum priests, confessors", "", "M0,-21.5 L0,-14 M-8,-21.5 L8,-21.5 M17,10 L23,3 L18,-3 L24,-10 L19,-16 L25,-21.5 M-17,10 L-23,3 L-18,-3 L-24,-10 L-19,-16 L-25,-21.5", "M0,-17 L4,-14 L7,-9 L12,-8 L12,6 L8,11 L4,11 L4,14 L9,18 L9,23 L0,23 L-9,23 L-9,18 L-4,14 L-4,11 L-8,11 L-12,6 L-12,-8 L-7,-9 L-4,-14 Z M-2,-5 L2,-5 L2,-2 L7,-2 L7,2 L2,2 L2,8 L-2,8 L-2,2 L-7,2 L-7,-2 L-2,-2 Z"),
    a("psyker", "Sanctioned psykers (Primaris, Wyrdvanes)", "", "", "M-26,7 L-21.96,2.54 L-17.16,-1.1 L-11.78,-3.79 L-5.99,-5.44 L0,-6 L5.99,-5.44 L11.78,-3.79 L17.16,-1.1 L21.96,2.54 L26,7 L21.96,11.46 L17.16,15.1 L11.78,17.79 L5.99,19.44 L0,20 L-5.99,19.44 L-11.78,17.79 L-17.16,15.1 L-21.96,11.46 Z M-19,7 L-15.81,4.22 L-12.22,1.98 L-8.33,0.34 L-4.22,-0.66 L0,-1 L4.22,-0.66 L8.33,0.34 L12.22,1.98 L15.81,4.22 L19,7 L15.81,9.78 L12.22,12.02 L8.33,13.66 L4.22,14.66 L0,15 L-4.22,14.66 L-8.33,13.66 L-12.22,12.02 L-15.81,9.78 Z M7,7 L6.31,10.04 L4.36,12.47 L1.56,13.82 L-1.56,13.82 L-4.36,12.47 L-6.31,10.04 L-7,7 L-6.31,3.96 L-4.36,1.53 L-1.56,0.18 L1.56,0.18 L4.36,1.53 L6.31,3.96 Z M2.5,7 L1.77,8.77 L0,9.5 L-1.77,8.77 L-2.5,7 L-1.77,5.23 L0,4.5 L1.77,5.23 Z M-3,-6 L3,-6 L1,-12 L5.5,-12 L-1,-24 L-0.5,-15.5 L-5,-15.5 Z M-18.23,-0.99 L-13.77,-5.01 L-19.27,-8.13 L-15.93,-11.14 L-28.79,-15.71 L-22.73,-9.73 L-26.07,-6.71 Z M18.23,-0.99 L13.77,-5.01 L19.27,-8.13 L15.93,-11.14 L28.79,-15.71 L22.73,-9.73 L26.07,-6.71 Z"),
    a("astropath", "Astropaths, astropathic choirs", "", "M-21,0 L-18,-4.06 L-14.22,-7.42 L-9.83,-9.93 L-5.03,-11.48 L0,-12 L5.03,-11.48 L9.83,-9.93 L14.22,-7.42 L18,-4.06 L21,0 L18,4.06 L14.22,7.42 L9.83,9.93 L5.03,11.48 L0,12 L-5.03,11.48 L-9.83,9.93 L-14.22,7.42 L-18,4.06 Z M22.06,-17.24 L25.31,-11.98 L27.32,-6.14 L28,0 L27.32,6.14 L25.31,11.98 L22.06,17.24 M-22.06,17.24 L-25.31,11.98 L-27.32,6.14 L-28,0 L-27.32,-6.14 L-25.31,-11.98 L-22.06,-17.24 M29.01,-16.75 L31.86,-10.35 L33.32,-3.5 L33.32,3.5 L31.86,10.35 L29.01,16.75 M-29.01,16.75 L-31.86,10.35 L-33.32,3.5 L-33.32,-3.5 L-31.86,-10.35 L-29.01,-16.75", "M-24,-1 L24,-1 L24,6 L-24,6 Z M-8,-2 L-7.39,-5.06 L-5.66,-7.66 L-3.06,-9.39 L0,-10 L3.06,-9.39 L5.66,-7.66 L7.39,-5.06 L8,-2 Z"),
    a("inquisition", "Inquisition", "", "", "M0,-24 L18,-24 L18,-18 L5,-18 L5,-15 L11,-15 L11,-11 L5,-11 L5,-9 L10,-9 L13,-6 L13,1 L9,4 L8,8 L5,8 L5,11 L11,11 L11,15 L5,15 L5,18 L18,18 L18,24 L0,24 L-18,24 L-18,18 L-5,18 L-5,15 L-11,15 L-11,11 L-5,11 L-5,8 L-8,8 L-9,4 L-13,1 L-13,-6 L-10,-9 L-5,-9 L-5,-11 L-11,-11 L-11,-15 L-5,-15 L-5,-18 L-18,-18 L-18,-24 Z M2,-5 L9,-5 L9,-1 L3,0 Z M-2,-5 L-9,-5 L-9,-1 L-3,0 Z"),
    a("enginseer", "Enginseers, Mechanicus (cog)", "", "", "M-4.22,-18.01 L-4.22,-23.63 L4.22,-23.63 L4.22,-18.01 L7.08,-17.09 L9.75,-15.72 L13.72,-19.69 L19.69,-13.72 L15.72,-9.75 L17.09,-7.08 L18.01,-4.22 L23.63,-4.22 L23.63,4.22 L18.01,4.22 L17.09,7.08 L15.72,9.75 L19.69,13.72 L13.72,19.69 L9.75,15.72 L7.08,17.09 L4.22,18.01 L4.22,23.63 L-4.22,23.63 L-4.22,18.01 L-7.08,17.09 L-9.75,15.72 L-13.72,19.69 L-19.69,13.72 L-15.72,9.75 L-17.09,7.08 L-18.01,4.22 L-23.63,4.22 L-23.63,-4.22 L-18.01,-4.22 L-17.09,-7.08 L-15.72,-9.75 L-19.69,-13.72 L-13.72,-19.69 L-9.75,-15.72 L-7.08,-17.09 Z M12.26,2.44 L10.39,6.94 L6.94,10.39 L2.44,12.26 L-2.44,12.26 L-6.94,10.39 L-10.39,6.94 L-12.26,2.44 L-12.26,-2.44 L-10.39,-6.94 L-6.94,-10.39 L-2.44,-12.26 L2.44,-12.26 L6.94,-10.39 L10.39,-6.94 L12.26,-2.44 Z M0,-10 L6,-10 L9,-6 L9,0 L6,3 L5,8 L0,8 L-5,8 L-6,3 L-9,0 L-9,-6 L-6,-10 Z M-7,-4 L-2,-4 L-2,1 L-6,1 Z M2,-5 L7,-5 L7,1 L2,1 Z M3.5,-3.5 L5.5,-3.5 L5.5,-0.5 L3.5,-0.5 Z"),
    a("ogryn", "Ogryns, Bullgryns", "", "M6,18 L19,-6", "M-34,-18 L-8,-22 L1,-16 L1,18 L-8,24 L-34,21 Z M-27,-11 L-8,-13 L-8,-8 L-27,-6 Z M-29.5,-1 L-12.5,-2 L-12.5,17.5 L-29.5,16.5 Z M-25.5,3 L-16.5,2.5 L-16.5,13.5 L-25.5,13 Z M6.47,-5.96 L11.23,-14.76 L9.47,-15.71 L11.86,-20.11 L34.72,-7.72 L32.34,-3.33 L30.58,-4.28 L25.81,4.51 Z"),
    a("medical", "Medicae (medics, aid stations)", "M0,-100 L0,100 M-100,0 L100,0", "", ""),
    a("mortuary", "Mortuary teams, burial parties (skull)", "", "", "M0,-24 L9,-23 L16,-19 L20,-12 L21,-4 L19,3 L15,7 L14,11 L13,16 L10,21 L5,24 L0,24 L-5,24 L-10,21 L-13,16 L-14,11 L-15,7 L-19,3 L-21,-4 L-20,-12 L-16,-19 L-9,-23 Z M3,-9 L12,-11 L16,-5 L13,0 L5,0 L3,-4 Z M-3,-9 L-12,-11 L-16,-5 L-13,0 L-5,0 L-3,-4 Z M0,3 L3,8 L0,10 L-3,8 Z M-8,14 L-5.5,14 L-5.5,20 L-8,20 Z M-3,14 L-0.5,14 L-0.5,21 L-3,21 Z M2,14 L4.5,14 L4.5,21 L2,21 Z M7,14 L9.5,14 L9.5,19 L7,19 Z"),
    a("supply", "Supply, quartermasters", "M-100,60 L100,60", "", ""),
    a("transport", "Transport, motor pool, supply columns", "", "M21,0 L19.4,8.04 L14.85,14.85 L8.04,19.4 L0,21 L-8.04,19.4 L-14.85,14.85 L-19.4,8.04 L-21,0 L-19.4,-8.04 L-14.85,-14.85 L-8.04,-19.4 L0,-21 L8.04,-19.4 L14.85,-14.85 L19.4,-8.04 Z M-21,0 L21,0 M0,-21 L0,21 M-14.85,-14.85 L14.85,14.85 M14.85,-14.85 L-14.85,14.85", ""),
    a("maintenance", "Workshops, maintenance, recovery (Atlas)", "", "M-17,0 L17,0 M-30.14,-6.13 L-26.94,-7.76 L-23.34,-7.83 L-20.07,-6.3 L-17.81,-3.51 L-17,0 L-17.81,3.51 L-20.07,6.3 L-23.34,7.83 L-26.94,7.76 L-30.14,6.13 M30.14,6.13 L26.94,7.76 L23.34,7.83 L20.07,6.3 L17.81,3.51 L17,0 L17.81,-3.51 L20.07,-6.3 L23.34,-7.83 L26.94,-7.76 L30.14,-6.13", ""),
    a("labour", "Labour Corps, pioneers", "", "M-27,19 L15,-8 M-26,-14 L7,7 M-29.22,-8.94 L-22.78,-19.06", "M4.12,-21.22 L13.2,-16.35 L19.21,-10.7 L21.85,-2.89 L22.51,7.38 L18.79,-2.11 L16.32,-4.09 L12.96,-1.93 L8.63,-8.66 L12,-10.82 L11.21,-13.89 Z M6.65,3.82 L10.87,6.5 L14.4,2.82 L22.84,8.19 L23.03,17.2 L14.78,20.84 L6.35,15.47 L8.19,10.72 L3.97,8.04 Z"),
    a("scribe", "Scribes, Administratum, records", "", "", "M-23,7 L23,7 L23,21 L-23,21 Z M-33,3 L-26,3 L-26,24 L-33,24 Z M26,3 L33,3 L33,24 L26,24 Z M-19,11 L12,11 L12,13.5 L-19,13.5 Z M-19,16 L4,16 L4,18.5 L-19,18.5 Z M-12,4 L-6.91,-1.09 L-5.21,-8.16 L5.51,-17.51 L17.21,-22.12 L25.64,-20.44 L22.38,-14.15 L12.86,-6.19 L0.51,0.64 L-5.28,1.42 Z M-3.63,-2.51 L21.46,-18.8 L22.44,-17.29 L-2.65,-1 Z"),
    a("rotary", "Air assault craft (Valkyrie, Vendetta, Vulture)", "M-53.33,-30 L53.33,30 L53.33,-30 L-53.33,30 Z", "", ""),
    a("fixedwing", "Fixed-wing aircraft (Thunderbolt, Lightning, Marauder)", "M0,0 L13.65,-11.88 L26.52,-21.12 L38.44,-27.72 L49.26,-31.68 L58.83,-33 L67.01,-31.68 L73.63,-27.72 L78.55,-21.12 L81.61,-11.88 L82.67,0 L81.61,11.88 L78.55,21.12 L73.63,27.72 L67.01,31.68 L58.83,33 L49.26,31.68 L38.44,27.72 L26.52,21.12 L13.65,11.88 L0,0 L-13.65,-11.88 L-26.52,-21.12 L-38.44,-27.72 L-49.26,-31.68 L-58.83,-33 L-67.01,-31.68 L-73.63,-27.72 L-78.55,-21.12 L-81.61,-11.88 L-82.67,0 L-81.61,11.88 L-78.55,21.12 L-73.63,27.72 L-67.01,31.68 L-58.83,33 L-49.26,31.68 L-38.44,27.72 L-26.52,21.12 L-13.65,11.88 Z", "", ""),
    a("lander", "Orbital landers, dropships, shuttles", "", "M0,-21.5 L0,-14 M-19,-21.5 L-19,-10 M19,-21.5 L19,-10", "M0,-9 L4,-12 L9,-12 L10,-6 L31,-6 L34,-1 L8,13 L0,24 L-8,13 L-34,-1 L-31,-6 L-10,-6 L-9,-12 L-4,-12 Z M-3,7 L3,7 L0,14 Z"),
    a("voidship", "Voidships, fleet liaison", "", "", "M-36,-4 L-31,-4 L-31,-8 L-25,-8 L-25,-14 L-21,-14 L-19,-24 L-17,-14 L-13,-14 L-13,-10 L-9,-10 L-7,-18 L-5,-10 L0,-10 L0,-6 L14,-6 L21,-3 L36,1 L21,7 L19,12 L5,12 L1,19 L-3,12 L-26,12 L-31,8 L-36,8 L-36,5 L-33,5 L-33,1 L-36,1 Z M-22,-4 L10,-4 L10,-1 L-22,-1 Z M-22,3 L14,3 L14,6 L-22,6 Z"),
    a("boat", "Riverine craft, gunboats, landing craft", "", "M-31,21.5 L-25,18.5 L-19,21.5 L-13,18.5 L-7,21.5 L-1,18.5 L5,21.5 L11,18.5 L17,21.5 L23,18.5 L29,21.5", "M-34,1 L-16,1 L-16,-13 L-2,-13 L3,-5 L3,1 L10,1 L10,-4 L13,-7 L19,-7 L19,-6 L34,-6 L34,-2 L19,-2 L19,1 L28,1 L36,-4 L29,14 L-28,14 L-34,8 Z M-13,-10 L-4,-10 L-1,-5 L-13,-5 Z"),
    a("titan", "Titans and Knights", "", "", "M0,-24 L5,-24 L6,-19 L16,-19 L24,-15 L27,-11 L33,-11 L35,-7 L35,11 L32,14 L28,12 L28,-2 L21,-4 L15,4 L17,6 L19,12 L16,17 L19,22 L19,24 L7,24 L8,18 L6,11 L0,9 L-6,11 L-8,18 L-7,24 L-19,24 L-19,22 L-16,17 L-19,12 L-17,6 L-15,4 L-21,-4 L-28,-2 L-28,12 L-32,14 L-35,11 L-35,-7 L-33,-11 L-27,-11 L-24,-15 L-16,-19 L-6,-19 L-5,-24 Z M-13,-14 L13,-14 L10,-10 L-10,-10 Z"),
];

#[rustfmt::skip]
pub const MOD1: &[Art] = &[
    a("plasma", "Plasma weapons", "", "", "M0,-7 L1.59,-2.4 L7.92,-4.95 L3.84,-0.99 L11.2,0 L3.84,0.99 L7.92,4.95 L1.59,2.4 L0,7 L-1.59,2.4 L-7.92,4.95 L-3.84,0.99 L-11.2,0 L-3.84,-0.99 L-7.92,-4.95 L-1.59,-2.4 Z M1.6,0 L1.13,1.13 L0,1.6 L-1.13,1.13 L-1.6,0 L-1.13,-1.13 L0,-1.6 L1.13,-1.13 Z"),
    a("melta", "Melta weapons", "", "M-10.5,5.2 L-7.2,1.7 L-10.8,-1.7 L-7.5,-5.2 M-1.5,5.2 L1.8,1.7 L-1.8,-1.7 L1.5,-5.2 M7.5,5.2 L10.8,1.7 L7.2,-1.7 L10.5,-5.2", ""),
    a("flamer", "Flamers", "", "", "M1,-7 L3.5,-2.5 L5.5,-4.5 L7,0 L5.5,4.5 L2.5,7 L-2.5,7 L-5.5,4.5 L-7,0 L-4.5,-3.5 L-2.5,-0.5 L-1.5,-4.5 Z"),
    a("heavy", "Heavy stubbers, bolters, autocannons", "", "", "M-12.6,7 L-12.6,-2 L-11.6,-5.5 L-10,-7 L-8.4,-5.5 L-7.4,-2 L-7.4,7 Z M-2.6,7 L-2.6,-2 L-1.6,-5.5 L0,-7 L1.6,-5.5 L2.6,-2 L2.6,7 Z M7.4,7 L7.4,-2 L8.4,-5.5 L10,-7 L11.6,-5.5 L12.6,-2 L12.6,7 Z"),
    a("antiarmour", "Lascannons, missile launchers", "", "M-12,5.2 L0,-4.5 L12,5.2", ""),
    a("grenades", "Grenade launchers, demolitions", "", "", "M4,2 L3.5,4.17 L2.12,5.91 L0.11,6.87 L-2.11,6.87 L-4.12,5.91 L-5.5,4.17 L-6,2 L-5.5,-0.17 L-4.12,-1.91 L-2.11,-2.87 L0.11,-2.87 L2.12,-1.91 L3.5,-0.17 Z M-3.5,-3.4 L1.5,-3.4 L1.5,-7 L-3.5,-7 Z M1.5,-7 L6.5,-6 L9,-1 L7,-0.5 L5,-4.2 L1.5,-4.8 Z"),
    a("longlas", "Long-las (sniper rifles)", "", "", "M6.8,0 L6.28,2.6 L4.81,4.81 L2.6,6.28 L0,6.8 L-2.6,6.28 L-4.81,4.81 L-6.28,2.6 L-6.8,0 L-6.28,-2.6 L-4.81,-4.81 L-2.6,-6.28 L0,-6.8 L2.6,-6.28 L4.81,-4.81 L6.28,-2.6 Z M4.2,0 L3.88,1.61 L2.97,2.97 L1.61,3.88 L0,4.2 L-1.61,3.88 L-2.97,2.97 L-3.88,1.61 L-4.2,0 L-3.88,-1.61 L-2.97,-2.97 L-1.61,-3.88 L0,-4.2 L1.61,-3.88 L2.97,-2.97 L3.88,-1.61 Z M6.8,-1.1 L14,-1.1 L14,1.1 L6.8,1.1 Z M-6.8,-1.1 L-14,-1.1 L-14,1.1 L-6.8,1.1 Z M1.4,-1 L4.2,-1 L4.2,1 L1.4,1 Z M-1.4,-1 L-4.2,-1 L-4.2,1 L-1.4,1 Z M-1,1.4 L1,1.4 L1,4.2 L-1,4.2 Z M-1,-1.4 L1,-1.4 L1,-4.2 L-1,-4.2 Z"),
    a("melee", "Close-combat weapons", "", "M-13,5.2 L13,-5.2 M13,5.2 L-13,-5.2 M-10.2,1 L-6.8,4.6 M10.2,1 L6.8,4.6", ""),
    a("siege", "Siege, demolition ordnance", "", "", "M-15,7 L-15,-7 L-9,-7 L-9,-2.5 L-3,-2.5 L-3,-7 L3,-7 L3,-2.5 L9,-2.5 L9,-7 L15,-7 L15,7 Z"),
    a("vox", "Vox (signals)", "", "M-14,-4.5 L-1.5,2.5 L1.5,-2.5 L14,4.5", ""),
    a("medic", "Medicae", "", "", "M-2.3,-7 L2.3,-7 L2.3,-2.3 L7,-2.3 L7,2.3 L2.3,2.3 L2.3,7 L-2.3,7 L-2.3,2.3 L-7,2.3 L-7,-2.3 L-2.3,-2.3 Z"),
    a("gas", "Gas masks, chem and rad gear", "", "", "M-6,-7 L6,-7 L10.5,-3 L9.5,1 L4,2.5 L-4,2.5 L-9.5,1 L-10.5,-3 Z M-1.9,-2.6 L-2.26,-1.25 L-3.25,-0.26 L-4.6,0.1 L-5.95,-0.26 L-6.94,-1.25 L-7.3,-2.6 L-6.94,-3.95 L-5.95,-4.94 L-4.6,-5.3 L-3.25,-4.94 L-2.26,-3.95 Z M7.3,-2.6 L6.94,-1.25 L5.95,-0.26 L4.6,0.1 L3.25,-0.26 L2.26,-1.25 L1.9,-2.6 L2.26,-3.95 L3.25,-4.94 L4.6,-5.3 L5.95,-4.94 L6.94,-3.95 Z M-3.5,2.5 L3.5,2.5 L5,7 L-5,7 Z"),
    a("banner", "Standard, colour party", "", "", "M-10,-7 L13,-3.5 L-7.5,0 L-7.5,7 L-10,7 Z"),
];

#[rustfmt::skip]
pub const MOD2: &[Art] = &[
    a("veteran", "Veteran", "", "", "M-12,-2 L0,-7 L12,-2 L12,1 L0,-4 L-12,1 Z M-12,4 L0,-1 L12,4 L12,7 L0,2 L-12,7 Z"),
    a("elite", "Elite (Kasrkin, Grenadiers, Scions)", "", "", "M-13,7 L-15,-7 L-7,0 L0,-7 L7,0 L15,-7 L13,7 Z"),
    a("conscript", "Conscripts, levy", "", "", "M-16,-1.5 L0,-1.5 L0,-7 L16,-7 L16,-4.25 L3.5,-4.25 L3.5,-1.5 L16,-1.5 L16,1.5 L3.5,1.5 L3.5,4.25 L16,4.25 L16,7 L0,7 L0,1.5 L-16,1.5 Z"),
    a("whiteshield", "Whiteshields (cadets)", "", "M-7,-5 L7,-5 L7,0.5 L0,4.6 L-7,0.5 Z", ""),
    a("penal", "Penal legion", "", "M-5,-4 L-3,-3.46 L-1.54,-2 L-1,0 L-1.54,2 L-3,3.46 L-5,4 L-10,4 L-12,3.46 L-13.46,2 L-14,0 L-13.46,-2 L-12,-3.46 L-10,-4 Z M10,-4 L12,-3.46 L13.46,-2 L14,0 L13.46,2 L12,3.46 L10,4 L5,4 L3,3.46 L1.54,2 L1,0 L1.54,-2 L3,-3.46 L5,-4 Z M-5,0 L5,0", ""),
    a("carapace", "Heavy (carapace armour)", "", "", "M-14,-5 L14,-5 L16,-3 L16,3 L14,5 L-14,5 L-16,3 L-16,-3 Z"),
    a("light", "Light, irregular", "", "", "M-11,-4 L-7,0 L-11,4 L-15,0 Z M0,-4 L4,0 L0,4 L-4,0 Z M11,-4 L15,0 L11,4 L7,0 Z"),
    a("drop", "Drop troops (grav-chute)", "", "M-13,4.5 L-12.75,2.74 L-12.01,1.06 L-10.81,-0.5 L-9.19,-1.86 L-7.22,-2.98 L-4.97,-3.81 L-2.54,-4.33 L0,-4.5 L2.54,-4.33 L4.97,-3.81 L7.22,-2.98 L9.19,-1.86 L10.81,-0.5 L12.01,1.06 L12.75,2.74 L13,4.5", ""),
    a("airassault", "Air-mobile (Valkyrie-borne)", "", "M-12,-4 L12,4 L12,-4 L-12,4 Z", ""),
    a("jump", "Jump packs", "", "", "M0,-3 L7,-6 L16,-7 L11,-2 L13,1 L7,1.5 L8,5 L0,6 L-8,5 L-7,1.5 L-13,1 L-11,-2 L-16,-7 L-7,-6 Z"),
    a("mounted", "Beast-mounted", "", "", "M-11,7 L-11,-3 L-7,-7 L7,-7 L11,-3 L11,7 L7,7 L7,-1 L4.5,-3.5 L-4.5,-3.5 L-7,-1 L-7,7 Z"),
    a("tracked", "Tracked (in carriers)", "", "M9,-4 L10.53,-3.7 L11.83,-2.83 L12.7,-1.53 L13,0 L12.7,1.53 L11.83,2.83 L10.53,3.7 L9,4 L-9,4 L-10.53,3.7 L-11.83,2.83 L-12.7,1.53 L-13,0 L-12.7,-1.53 L-11.83,-2.83 L-10.53,-3.7 L-9,-4 Z", ""),
    a("wheeled", "Wheeled (trucks)", "", "", "M-5.8,0 L-6.27,2.04 L-7.57,3.67 L-9.45,4.58 L-11.55,4.58 L-13.43,3.67 L-14.73,2.04 L-15.2,0 L-14.73,-2.04 L-13.43,-3.67 L-11.55,-4.58 L-9.45,-4.58 L-7.57,-3.67 L-6.27,-2.04 Z M-8.4,0 L-8.61,0.91 L-9.19,1.64 L-10.03,2.05 L-10.97,2.05 L-11.81,1.64 L-12.39,0.91 L-12.6,0 L-12.39,-0.91 L-11.81,-1.64 L-10.97,-2.05 L-10.03,-2.05 L-9.19,-1.64 L-8.61,-0.91 Z M4.7,0 L4.23,2.04 L2.93,3.67 L1.05,4.58 L-1.05,4.58 L-2.93,3.67 L-4.23,2.04 L-4.7,0 L-4.23,-2.04 L-2.93,-3.67 L-1.05,-4.58 L1.05,-4.58 L2.93,-3.67 L4.23,-2.04 Z M2.1,0 L1.89,0.91 L1.31,1.64 L0.47,2.05 L-0.47,2.05 L-1.31,1.64 L-1.89,0.91 L-2.1,0 L-1.89,-0.91 L-1.31,-1.64 L-0.47,-2.05 L0.47,-2.05 L1.31,-1.64 L1.89,-0.91 Z M15.2,0 L14.73,2.04 L13.43,3.67 L11.55,4.58 L9.45,4.58 L7.57,3.67 L6.27,2.04 L5.8,0 L6.27,-2.04 L7.57,-3.67 L9.45,-4.58 L11.55,-4.58 L13.43,-3.67 L14.73,-2.04 Z M12.6,0 L12.39,0.91 L11.81,1.64 L10.97,2.05 L10.03,2.05 L9.19,1.64 L8.61,0.91 L8.4,0 L8.61,-0.91 L9.19,-1.64 L10.03,-2.05 L10.97,-2.05 L11.81,-1.64 L12.39,-0.91 Z"),
    a("towed", "Towed", "", "", "M-6.5,0 L-6.95,1.95 L-8.19,3.52 L-10,4.39 L-12,4.39 L-13.81,3.52 L-15.05,1.95 L-15.5,0 L-15.05,-1.95 L-13.81,-3.52 L-12,-4.39 L-10,-4.39 L-8.19,-3.52 L-6.95,-1.95 Z M-9,0 L-9.2,0.87 L-9.75,1.56 L-10.55,1.95 L-11.45,1.95 L-12.25,1.56 L-12.8,0.87 L-13,0 L-12.8,-0.87 L-12.25,-1.56 L-11.45,-1.95 L-10.55,-1.95 L-9.75,-1.56 L-9.2,-0.87 Z M15.5,0 L15.05,1.95 L13.81,3.52 L12,4.39 L10,4.39 L8.19,3.52 L6.95,1.95 L6.5,0 L6.95,-1.95 L8.19,-3.52 L10,-4.39 L12,-4.39 L13.81,-3.52 L15.05,-1.95 Z M13,0 L12.8,0.87 L12.25,1.56 L11.45,1.95 L10.55,1.95 L9.75,1.56 L9.2,0.87 L9,0 L9.2,-0.87 L9.75,-1.56 L10.55,-1.95 L11.45,-1.95 L12.25,-1.56 L12.8,-0.87 Z M-6.6,-1.5 L6.6,-1.5 L6.6,1.5 L-6.6,1.5 Z"),
    a("amphibious", "Amphibious", "", "M-14,0 L-12.25,-2.26 L-10.5,-3.2 L-8.75,-2.26 L-7,0 L-5.25,2.26 L-3.5,3.2 L-1.75,2.26 L0,0 L1.75,-2.26 L3.5,-3.2 L5.25,-2.26 L7,0 L8.75,2.26 L10.5,3.2 L12.25,2.26 L14,0", ""),
    a("tunnelling", "Subterranean, tunnel fighters", "", "", "M-4,-7 L4,-7 L4,-1 L11,-1 L0,7 L-11,-1 L-4,-1 Z"),
    a("mountain", "Mountain troops", "", "", "M0,-7 L9,7 L-9,7 Z"),
    a("iceworld", "Ice world (cold weather)", "", "", "M3.05,-0.95 L4.38,-3.25 L6.02,-2.3 L5.25,-0.95 L7.4,-0.95 L7.4,0.95 L5.25,0.95 L6.02,2.3 L4.38,3.25 L3.05,0.95 L1.65,0.95 L2.35,2.17 L5,2.17 L5,4.07 L3.45,4.07 L4.52,5.93 L2.88,6.88 L1.8,5.02 L1.02,6.36 L-0.62,5.41 L0.7,3.12 L0,1.9 L-0.7,3.12 L0.62,5.41 L-1.02,6.36 L-1.8,5.02 L-2.88,6.88 L-4.52,5.93 L-3.45,4.07 L-5,4.07 L-5,2.17 L-2.35,2.17 L-1.65,0.95 L-3.05,0.95 L-4.38,3.25 L-6.02,2.3 L-5.25,0.95 L-7.4,0.95 L-7.4,-0.95 L-5.25,-0.95 L-6.02,-2.3 L-4.38,-3.25 L-3.05,-0.95 L-1.65,-0.95 L-2.35,-2.17 L-5,-2.17 L-5,-4.07 L-3.45,-4.07 L-4.52,-5.93 L-2.88,-6.88 L-1.8,-5.02 L-1.02,-6.36 L0.62,-5.41 L-0.7,-3.12 L0,-1.9 L0.7,-3.12 L-0.62,-5.41 L1.02,-6.36 L1.8,-5.02 L2.88,-6.88 L4.52,-5.93 L3.45,-4.07 L5,-4.07 L5,-2.17 L2.35,-2.17 L1.65,-0.95 Z"),
    a("deathworld", "Death world (jungle)", "", "", "M-10.5,4.4 L-8.74,1.97 L-6.86,-0.11 L-4.84,-1.85 L-2.7,-3.25 L-0.42,-4.31 L1.98,-5.01 L4.52,-5.38 L7.18,-5.4 L9.98,-5.07 L12.9,-4.4 L11.14,-1.97 L9.26,0.11 L7.24,1.85 L5.1,3.25 L2.82,4.31 L0.42,5.01 L-2.12,5.38 L-4.78,5.4 L-7.58,5.07 Z M-7.42,2.66 L8.96,-3.51 L9.35,-2.48 L-7.03,3.69 Z M-10.82,3.56 L-10.18,5.25 L-11.83,6.83 L-12.39,5.33 Z"),
    a("desert", "Desert, ash waste", "", "", "M-15,7 L-15,5 L-13.75,4.45 L-12.5,3.37 L-11.25,2.07 L-10,0.68 L-8.75,-0.61 L-7.5,-1.56 L-6.25,-1.99 L-5,-1.8 L-3.75,-1.04 L-2.5,0.14 L-1.25,1.52 L0,2.87 L1.25,1.81 L2.5,-0.69 L3.75,-3.33 L5,-5.46 L6.25,-6.47 L7.5,-6.03 L8.75,-4.28 L10,-1.76 L11.25,0.86 L12.5,3.07 L13.75,4.64 L15,5 L15,7 Z"),
];

/// (id, label). Each look has its own colours for them, in this order: NATO APP-6's are the app6 look's.
pub const STANDINGS: &[(&str, &str)] = &[
    ("friend", "Friendly (Imperial)"),
    ("hostile", "Hostile (xenos, heretic, traitor)"),
    ("neutral", "Neutral"),
    ("unknown", "Unknown"),
];

/// (id, label, mark, count), the NATO echelons. Marks: c = team, d = dot, b = bar, x = cross.
pub const SIZES: &[(&str, &str, char, usize)] = &[
    ("team", "\u{d8} Fire team / crew", 'c', 1),
    ("squad", "\u{25cf} Squad", 'd', 1),
    ("section", "\u{25cf}\u{25cf} Section", 'd', 2),
    ("platoon", "\u{25cf}\u{25cf}\u{25cf} Platoon / squadron of vehicles", 'd', 3),
    ("company", "I Company / battery", 'b', 1),
    ("battalion", "II Battalion", 'b', 2),
    ("regiment", "III Regiment", 'b', 3),
    ("brigade", "X Brigade / battlegroup", 'x', 1),
    ("division", "XX Division", 'x', 2),
    ("corps", "XXX Corps / korps", 'x', 3),
    ("army", "XXXX Army", 'x', 4),
    ("armygroup", "XXXXX Army group / crusade", 'x', 5),
    ("theatre", "XXXXXX Theatre / segmentum command", 'x', 6),
];

pub const STATUSES: &[(&str, &str)] = &[
    ("present", "Present"),
    ("expected", "Planned or anticipated (dashed)"),
    ("bloodied", "Under strength, mauled (one slash)"),
    ("destroyed", "Destroyed, struck from the rolls (crossed out)"),
];

/// A look for the whole chart, in either mode. `framing` picks the frames: "app6" by standing, "plain"
/// one box for all, anything else by service, or by folk. `tones` are [light, medium, dark] for each
/// standing, in its order; an `outline` look draws every mark in its dark tone, unfilled. `line` is the
/// ink of the lines that join a chart, best fainter than `ink`: a commander's pole or an arrow's stem
/// can lie right along one, and a size bar stands in line with the line from above, and in one ink
/// the line would swallow them. The last four are the look's own connecting lines, border, crest and
/// seal, each as an id of its mode's tables of them.
pub struct Style {
    pub id: &'static str,
    pub label: &'static str,
    pub framing: &'static str,
    pub paper: &'static str,
    pub ink: &'static str,
    pub line: &'static str,
    pub tones: [[&'static str; 3]; 4],
    pub outline: bool,
    pub lines: &'static str,
    pub border: &'static str,
    pub crest: &'static str,
    pub seal: &'static str,
}

const fn all(t: [&'static str; 3]) -> [[&'static str; 3]; 4] {
    [t, t, t, t]
}

/// The first is the look a new chart starts in.
#[rustfmt::skip]
pub const STYLES: &[Style] = &[
    Style { id: "munitorum", label: "Grimdark: Departmento Munitorum parchment", framing: "service", paper: "#eadcb6", ink: "#3a2716", line: "#80603a",
        tones: [["#c9d3cd", "#91a8a2", "#5b7570"], ["#e3b4a2", "#bb6750", "#7f3628"], ["#d5d9b1", "#a8af70", "#6d7341"], ["#ecd9a2", "#d0af5b", "#957730"]],
        outline: false, lines: "solid", border: "double", crest: "aquila", seal: "wax" },
    Style { id: "dataslate", label: "Grimdark: Administratum dataslate, green phosphor", framing: "service", paper: "#061309", ink: "#6dff9a", line: "#2e9c55",
        tones: [["#0b2914", "#134322", "#1d6233"], ["#2c1806", "#4b290b", "#764213"], ["#0d2622", "#164039", "#205e54"], ["#25270a", "#3d420f", "#5f6816"]],
        outline: false, lines: "dashed", border: "rule", crest: "aquila", seal: "none" },
    Style { id: "mechanicus", label: "Grimdark: Mechanicus noosphere, red and bone", framing: "service", paper: "#1d0b09", ink: "#f1e3c9", line: "#c98f2e",
        tones: [["#7c1b12", "#9e2619", "#c2321f"], ["#2d2d2d", "#404040", "#585858"], ["#38431f", "#4f5d2b", "#6a7b39"], ["#5c4a14", "#7a631c", "#9c7f25"]],
        outline: false, lines: "chain", border: "gothic", crest: "cog", seal: "none" },
    Style { id: "inquisition", label: "Grimdark: Inquisitorial dossier", framing: "service", paper: "#dad2bf", ink: "#121212", line: "#7d1010",
        tones: [["#c6c1b4", "#a09a8b", "#716b5e"], ["#d79c90", "#ab4a3b", "#701f16"], ["#c3c8b3", "#959c7f", "#646b51"], ["#d8c99c", "#b8a265", "#7f6c35"]],
        outline: false, lines: "solid", border: "double", crest: "inquisition", seal: "wax" },
    Style { id: "krieg", label: "Grimdark: Death Korps trench map", framing: "service", paper: "#b6af96", ink: "#25241e", line: "#4f4b3d",
        tones: [["#9ba18a", "#7c846b", "#5a614c"], ["#a98570", "#8b5e49", "#60402e"], ["#a5a88c", "#83876a", "#5f634b"], ["#b7a772", "#968651", "#6a5e36"]],
        outline: false, lines: "barbed", border: "rule", crest: "skull", seal: "none" },
    Style { id: "ecclesiarchy", label: "Grimdark: Ecclesiarchy illumination, gold and crimson", framing: "service", paper: "#f6edd8", ink: "#3c0e0e", line: "#b98a2e",
        tones: [["#f1dd9c", "#dab655", "#a98428"], ["#e4a8a2", "#b9372b", "#7e1b13"], ["#dbe2c6", "#aab98a", "#728259"], ["#e1d2ef", "#b49bd1", "#7e63a4"]],
        outline: false, lines: "double", border: "gothic", crest: "aquila", seal: "wax" },
    Style { id: "commissariat", label: "Grimdark: Officio Prefectus, black and crimson", framing: "service", paper: "#131313", ink: "#e7e7e7", line: "#a01d1d",
        tones: [["#2b2b2b", "#3b3b3b", "#4e4e4e"], ["#4b0f0f", "#6c1515", "#8f1c1c"], ["#243020", "#33442d", "#46603e"], ["#3b3517", "#544b21", "#70652d"]],
        outline: false, lines: "solid", border: "double", crest: "skull", seal: "none" },
    Style { id: "app6", label: "Military: NATO APP-6, full colour", framing: "app6", paper: "#ffffff", ink: "#000000", line: "#000000",
        tones: [["#80e0ff", "#00a8dc", "#006b8c"], ["#ff8080", "#ff3031", "#c80000"], ["#aaffaa", "#00e200", "#00a000"], ["#ffff80", "#ffff00", "#e1dc00"]],
        outline: false, lines: "solid", border: "none", crest: "none", seal: "none" },
    Style { id: "app6mono", label: "Military: NATO APP-6, black and white", framing: "app6", paper: "#ffffff", ink: "#000000", line: "#000000",
        tones: all(["#ffffff", "#d0d0d0", "#909090"]), outline: false, lines: "solid", border: "rule", crest: "none", seal: "none" },
    Style { id: "overlay", label: "Military: map overlay in chinagraph pencil", framing: "app6", paper: "#eef0e3", ink: "#1d2a3a", line: "#2349a8",
        tones: [["#bcd0f5", "#5b82d6", "#2349a8"], ["#f2b8b0", "#e0574a", "#c3261a"], ["#bfe3bf", "#4fae5c", "#1f7a32"], ["#f3e2a3", "#d9b23a", "#9c7a10"]],
        outline: true, lines: "solid", border: "none", crest: "none", seal: "none" },
    Style { id: "typescript", label: "Military: 1940s staff chart, typescript", framing: "plain", paper: "#f3eddc", ink: "#1f1e1b", line: "#1f1e1b",
        tones: all(["#f3eddc", "#dcd2b8", "#b3a68a"]), outline: false, lines: "solid", border: "double", crest: "none", seal: "none" },
    Style { id: "blueprint", label: "Military: general staff blueprint", framing: "app6", paper: "#1d4b8a", ink: "#f2f7ff", line: "#c4d8f5",
        tones: all(["#1d4b8a", "#2a62ab", "#143a6d"]), outline: false, lines: "solid", border: "rule", crest: "none", seal: "none" },
    Style { id: "eastern", label: "Military: Eastern-bloc staff map, own forces in red", framing: "app6", paper: "#f4f0e4", ink: "#1b1b1b", line: "#b22a20",
        tones: [["#f5b1a8", "#e04a3d", "#a52419"], ["#adc6f0", "#4170d0", "#1f3f88"], ["#c8e4bb", "#5ba658", "#2f6b2d"], ["#f2e29b", "#d8b42e", "#96770e"]],
        outline: false, lines: "solid", border: "none", crest: "none", seal: "none" },
    Style { id: "night", label: "Military: night map under a red lens", framing: "app6", paper: "#100b0a", ink: "#ff6a55", line: "#b03a2a",
        tones: all(["#100b0a", "#2c110d", "#4d1912"]), outline: false, lines: "solid", border: "none", crest: "none", seal: "none" },
];

/// The chart-wide choices that a look sets but the chart can change; each select also has "" for the look's own.
pub const FRAMINGS: &[(&str, &str)] = &[("app6", "NATO APP-6, shaped by standing"), ("service", "Imperial, shaped by service"), ("plain", "Plain boxes")];
pub const LINES: &[(&str, &str)] = &[("solid", "Solid"), ("dashed", "Dashed"), ("dotted", "Dotted"), ("chain", "Chain (dash and dot)"), ("double", "Double rule"), ("barbed", "Barbed wire")];
pub const BORDERS: &[(&str, &str)] = &[("none", "None"), ("rule", "Single rule"), ("double", "Double rule"), ("gothic", "Gothic (double rule, corner studs)")];
/// (id, label, the icon drawn as the crest)
pub const CRESTS: &[(&str, &str, &str)] = &[("none", "None", ""), ("aquila", "Aquila", "aquila"), ("skull", "Skull", "mortuary"), ("cog", "Cog Mechanicus", "enginseer"), ("inquisition", "Inquisitorial I", "inquisition")];
pub const SEALS: &[(&str, &str)] = &[("none", "None"), ("wax", "Wax seal and ribbons")];
