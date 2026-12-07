//! Reconnaissance des clics indépendante de la durée des images.
//!
//! egui mesure la durée d'un appui entre les débuts des images qui traitent l'appui et le
//! relâchement, et refuse le clic au-delà de `max_click_duration` (0,8 s). Une image
//! lente juste après l'appui (premier calcul de l'accrochage sur un grand projet, par
//! exemple) faisait perdre le premier clic d'une commande. Sur poste, le clic ne dépend
//! plus que du déplacement (6 px) ; en wasm32, l'appui long des écrans tactiles est gardé.
use eframe::egui;

pub(crate) fn regler(ctx: &egui::Context) {
    if cfg!(not(target_arch = "wasm32")) {
        ctx.options_mut(|o| o.input_options.max_click_duration = f64::INFINITY);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Appui traité dans une image, relâchement dans l'image suivante commencée 1,5 s
    /// plus tard (image lente entre les deux) : un clic sur la zone.
    fn clic_apres_image_lente(regle: bool) -> bool {
        let ctx = egui::Context::default();
        if regle {
            regler(&ctx);
        }
        let zone = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(400.0, 300.0));
        let p = egui::pos2(100.0, 100.0);
        let image = |t: f64, events: Vec<egui::Event>| {
            let entree = egui::RawInput { time: Some(t), screen_rect: Some(zone), events, ..Default::default() };
            let mut clic = false;
            let mut sortie = ctx.run_ui(entree, |ui| {
                clic |= ui.interact(zone, egui::Id::unique("vue"), egui::Sense::click_and_drag()).clicked();
            });
            sortie.textures_delta.clear();
            clic
        };
        let bouton = |pressed| egui::Event::PointerButton { pos: p, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
        image(0.0, vec![egui::Event::PointerMoved(p)]);
        image(0.1, vec![egui::Event::PointerMoved(p)]);
        image(0.2, vec![bouton(true)]);
        image(1.7, vec![bouton(false)]) | image(1.8, Vec::new())
    }

    #[test]
    fn clic_garde_apres_une_image_lente() {
        assert!(!clic_apres_image_lente(false), "egui seul : clic perdu (comportement à corriger)");
        assert!(clic_apres_image_lente(true));
    }
}
