
use macroquad::prelude::*;
use std::collections::HashMap;


pub struct AssetManager {
    textures: HashMap<String, Texture2D>,
    materials: HashMap<String, Material>,
}


impl AssetManager {
    pub async fn new() -> Self {
        let mut manager = Self {
            textures: HashMap::new(),
            materials: HashMap::new(),
        };

        // === Textures ===
        let card_tex: Texture2D = load_texture("assets/card_test.png")
            .await
            .unwrap_or_else(|err| {
                panic!(
                    "Fehler beim Laden von 'assets/card_test.png': {:?} | Aktueller Ordner: {:?}",
                    err,
                    std::env::current_dir()
                )
            });
        card_tex.set_filter(FilterMode::Nearest);
        manager.textures.insert("card_test".to_string(), card_tex);

        // === Materials ===

        manager
    }

    pub fn get_texture(&self, name: &str) -> &Texture2D {
        self.textures
            .get(name)
            .unwrap_or_else(|| panic!("Texture '{}' nicht im AssetManager gefunden!", name))
    }
}