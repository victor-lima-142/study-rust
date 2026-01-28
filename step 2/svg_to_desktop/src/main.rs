use std::fs::{self, File};
use std::io::Write;
use std::path::PathBuf;
use resvg::tiny_skia::{Pixmap, Transform};
use resvg::usvg::{Options, Tree};

fn main() -> anyhow::Result<()> {
    let app_name = "System Monitor App";

    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    let input_svg_path = PathBuf::from(manifest_dir).join("resources/system-monitor.svg");

    let output_icon_path = "system-monitor.png";
    let output_desktop_path = "system-monitor.desktop";
    let exec_command = "/usr/local/bin/system_monitor";

    if !input_svg_path.exists() {
        anyhow::bail!("Arquivo não encontrado: {:?}", input_svg_path);
    }

    println!("Lendo SVG de: {:?}", input_svg_path);

    println!("Convertendo SVG para PNG (512x512)...");
    convert_svg_to_png(&input_svg_path, output_icon_path, 512)?;

    println!("Gerando arquivo .desktop...");
    create_desktop_file(
        app_name,
        exec_command,
        output_icon_path,
        output_desktop_path
    )?;

    println!("Sucesso! Arquivos gerados.");
    Ok(())
}

fn convert_svg_to_png(input_path: &PathBuf, output_path: &str, target_width: u32) -> anyhow::Result<()> {
    let svg_data = fs::read(input_path)?;

    let opt = Options::default();
    let tree = Tree::from_data(&svg_data, &opt)?;

    let original_size = tree.size();
    let width_scale = target_width as f32 / original_size.width();
    let height_scale = target_width as f32 / original_size.height();

    let scale = width_scale.min(height_scale);

    let transform = Transform::from_scale(scale, scale);

    let final_width = (original_size.width() * scale) as u32;
    let final_height = (original_size.height() * scale) as u32;

    let mut pixmap = Pixmap::new(final_width, final_height)
        .ok_or_else(|| anyhow::anyhow!("Falha ao criar pixmap"))?;

    resvg::render(&tree, transform, &mut pixmap.as_mut());

    pixmap.save_png(output_path)?;

    Ok(())
}

fn create_desktop_file(name: &str, exec: &str, icon_path: &str, output_path: &str) -> anyhow::Result<()> {
    let abs_icon_path = fs::canonicalize(icon_path)?;
    let abs_icon_str = abs_icon_path.to_str().unwrap();

    let content = format!(
        r#"[Desktop Entry]
        Type=Application
        Name={name}
        Exec={exec}
        Icon={icon}
        Terminal=false
        Categories=Utility;System;
        "#,
        name = name,
        exec = exec,
        icon = abs_icon_str
    );

    let mut file = File::create(output_path)?;
    file.write_all(content.as_bytes())?;

    Ok(())
}