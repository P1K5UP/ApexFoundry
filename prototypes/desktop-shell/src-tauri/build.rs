use std::path::PathBuf;

fn main() {
    // Tauri's Windows resource build requires an ICO file even while installer
    // bundling is disabled. Generate a small ApexFoundry mark for local builds
    // so the source repository does not need to carry a binary asset.
    ensure_windows_icon();
    tauri_build::build()
}

fn ensure_windows_icon() {
    let manifest_dir = PathBuf::from(
        std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR is set by Cargo"),
    );
    let icon_dir = manifest_dir.join("icons");
    let icon_path = icon_dir.join("icon.ico");

    if icon_path.exists() {
        return;
    }

    std::fs::create_dir_all(&icon_dir).expect("create Tauri icon directory");

    // A 32x32, 32-bit Windows ICO with a graphite background and orange A mark.
    let width = 32usize;
    let height = 32usize;
    let xor_size = width * height * 4;
    let mask_stride = ((width + 31) / 32) * 4;
    let mask_size = mask_stride * height;
    let image_size = 40 + xor_size + mask_size;

    let mut ico = Vec::with_capacity(22 + image_size);
    ico.extend_from_slice(&[0, 0, 1, 0, 1, 0]); // ICONDIR
    ico.push(width as u8);
    ico.push(height as u8);
    ico.extend_from_slice(&[0, 0]); // palette and reserved
    ico.extend_from_slice(&1u16.to_le_bytes());
    ico.extend_from_slice(&32u16.to_le_bytes());
    ico.extend_from_slice(&(image_size as u32).to_le_bytes());
    ico.extend_from_slice(&22u32.to_le_bytes());

    // BITMAPINFOHEADER: height includes both XOR and AND masks.
    ico.extend_from_slice(&40u32.to_le_bytes());
    ico.extend_from_slice(&(width as i32).to_le_bytes());
    ico.extend_from_slice(&((height * 2) as i32).to_le_bytes());
    ico.extend_from_slice(&1u16.to_le_bytes());
    ico.extend_from_slice(&32u16.to_le_bytes());
    ico.extend_from_slice(&0u32.to_le_bytes());
    ico.extend_from_slice(&(xor_size as u32).to_le_bytes());
    ico.extend_from_slice(&2835i32.to_le_bytes());
    ico.extend_from_slice(&2835i32.to_le_bytes());
    ico.extend_from_slice(&0u32.to_le_bytes());
    ico.extend_from_slice(&0u32.to_le_bytes());

    // Windows DIB pixel rows are stored bottom-up in BGRA order.
    for y in (0..height).rev() {
        for x in 0..width {
            let xf = x as f32;
            let yf = y as f32;
            let left = 15.5 - yf * 0.43;
            let right = 16.5 + yf * 0.43;
            let on_leg = (yf >= 4.0 && yf <= 27.0)
                && ((xf - left).abs() <= 1.7 || (xf - right).abs() <= 1.7);
            let on_bar = (yf >= 19.0 && yf <= 21.0) && (xf >= 10.0 && xf <= 22.0);
            let (r, g, b) = if on_leg || on_bar {
                (242u8, 140u8, 40u8)
            } else {
                (23u8, 25u8, 28u8)
            };
            ico.extend_from_slice(&[b, g, r, 255]);
        }
    }

    // Fully transparent AND mask (all pixels are opaque in the XOR image).
    ico.resize(22 + image_size, 0);
    std::fs::write(&icon_path, ico).expect("write generated Tauri Windows icon");
}
