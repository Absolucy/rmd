use winit::window::Icon;

#[cfg(target_os = "windows")]
pub(super) fn window_icon() -> Option<Icon> {
    use winit::platform::windows::IconExtWindows;

    Icon::from_resource(1, None)
        .inspect_err(|e| log::error!("could not load the window icon: {e}"))
        .ok()
}

#[cfg(not(target_os = "windows"))]
pub(super) fn window_icon() -> Option<Icon> {
    use std::io::Cursor;

    use png::Decoder;

    const ICON_PNG: &[u8] = include_bytes!("../../assets/icon.png");

    let decode = || -> Result<Icon, String> {
        let mut reader = Decoder::new(Cursor::new(ICON_PNG))
            .read_info()
            .map_err(|e| e.to_string())?;
        let size = reader.output_buffer_size().ok_or("the icon is too large")?;
        let mut pixels = vec![0; size];
        let info = reader.next_frame(&mut pixels).map_err(|e| e.to_string())?;
        pixels.truncate(info.buffer_size());
        Icon::from_rgba(pixels, info.width, info.height).map_err(|e| e.to_string())
    };

    decode()
        .inspect_err(|e| log::error!("could not load the window icon: {e}"))
        .ok()
}
