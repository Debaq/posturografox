//! Ventana "Acerca de": versión, licencia y avisos de licencias de terceros.
//!
//! Varias pistas son CC-BY 4.0, que exige atribuir al autor allí donde se usa
//! la obra. El texto sale de `assets/musica/CREDITOS.txt` con `include_str!`:
//! hay una sola lista de créditos, y la que se ve en la app no puede quedar
//! desfasada de la que está en el repositorio.

use eframe::egui::{self, Color32};

const CREDITOS_AUDIO: &str = include_str!("../assets/musica/CREDITOS.txt");

/// Dibuja la ventana. `abierta` la controla quien llama (el botón de la barra
/// de estado) para que se pueda cerrar con la X.
pub fn ventana(ctx: &egui::Context, abierta: &mut bool, version: &str, acento: Color32) {
    egui::Window::new("ℹ Acerca de Posturografox")
        .open(abierta)
        .resizable(true)
        .default_width(640.0)
        .default_height(520.0)
        .collapsible(false)
        .show(ctx, |ui| contenido(ui, version, acento));
}

fn contenido(ui: &mut egui::Ui, version: &str, acento: Color32) {
    ui.label(egui::RichText::new(format!("Posturografox v{version}")).strong().size(16.0));
    ui.label("© 2026 Nicolás Baier Quezada · Licencia MIT");

    ui.add_space(10.0);
    ui.label(
        egui::RichText::new("LICENCIAS DE TERCEROS · AUDIO DEL MODO JUEGO")
            .small()
            .strong()
            .color(acento.gamma_multiply(0.75)),
    );
    ui.separator();

    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 1.0;
        for linea in CREDITOS_AUDIO.lines() {
            linea_ui(ui, linea);
        }
    });
}

/// Una línea del archivo de créditos, en monoespaciada para que se conserve la
/// sangría. Si trae una URL, esa parte se vuelve un enlace.
fn linea_ui(ui: &mut egui::Ui, linea: &str) {
    let Some(inicio) = linea.find("https://") else {
        ui.label(egui::RichText::new(linea).monospace());
        return;
    };
    let resto = &linea[inicio..];
    let fin = resto.find([' ', ')']).unwrap_or(resto.len());
    let (url, cola) = resto.split_at(fin);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.label(egui::RichText::new(&linea[..inicio]).monospace());
        ui.hyperlink_to(egui::RichText::new(url).monospace(), url);
        ui.label(egui::RichText::new(cola).monospace());
    });
}

#[cfg(test)]
mod tests {
    use super::CREDITOS_AUDIO;

    /// Todo .ogg que se embebe en el juego tiene que tener su entrada en los
    /// créditos: agregar un sonido sin acreditarlo es incumplir la licencia.
    #[test]
    fn cada_ogg_tiene_credito() {
        let carpeta = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/musica");
        let mut revisados = 0;
        for entrada in std::fs::read_dir(carpeta).unwrap() {
            let nombre = entrada.unwrap().file_name().into_string().unwrap();
            if nombre.ends_with(".ogg") {
                assert!(CREDITOS_AUDIO.contains(&nombre), "{nombre} no figura en CREDITOS.txt");
                revisados += 1;
            }
        }
        assert!(revisados > 0);
    }
}
