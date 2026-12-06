/// The embedded faces: Inter 4.001 in the approved weight order (`FONT.family`), then
/// JetBrains Mono 2.304 Regular (`FONT.mono`), the face behind `TextStyle::mono()` when an app
/// passes `families: (FONT.family, FONT.mono)`.
pub static FONTS: [&[u8]; 5] = [
    include_bytes!("../assets/fonts/Inter-Regular.ttf"),
    include_bytes!("../assets/fonts/Inter-Medium.ttf"),
    include_bytes!("../assets/fonts/Inter-SemiBold.ttf"),
    include_bytes!("../assets/fonts/Inter-Bold.ttf"),
    include_bytes!("../assets/fonts/JetBrainsMono-Regular.ttf"),
];
