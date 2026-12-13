use raylib_sys as rl;

fn main() {
    unsafe {
        let smoke = std::env::var_os("TIDE_SMOKE").is_some();
        rl::SetConfigFlags(if smoke { 128 } else { 4 | 8192 });
        let (width, height) = if cfg!(feature = "gizlet-os") {
            (0, 0)
        } else {
            (1024, 768)
        };
        rl::InitWindow(width, height, c"Tidepost Rush".as_ptr());
        rl::SetTargetFPS(60);
        let mut input = gizlet_device_input::Input::default();
        loop {
            let frame = input.read(rl::GetTime());
            rl::BeginDrawing();
            rl::ClearBackground(rl::Color {
                r: 0,
                g: 138,
                b: 171,
                a: 255,
            });
            let size = rl::GetScreenHeight() / 12;
            rl::DrawText(
                c"TIDEPOST RUSH".as_ptr(),
                rl::GetScreenWidth() / 6,
                5 * size,
                size,
                rl::Color {
                    r: 255,
                    g: 255,
                    b: 245,
                    a: 255,
                },
            );
            rl::EndDrawing();
            if smoke || rl::WindowShouldClose() || frame.active(gizlet_device_input::Button::B) {
                break;
            }
        }
        rl::CloseWindow();
    }
}
