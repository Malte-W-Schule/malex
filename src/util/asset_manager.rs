
use macroquad::prelude::*;
use std::collections::HashMap;
use crate::shader_and_light::disolve_shader::DissolveMaterial;
use crate::shader_and_light::select_shader::SelectMaterial;

// todo, via enum not string
// todo update? change? materials, call methods for materials/textures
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

        // todo box? materials "dynamic" enums?
        //let dissolve_material = DissolveMaterial::new();
        //manager.materials.insert("dissolve_material".to_string(),dissolve_material);

        // todo box? materials "dynamic" enums
        //let select_material = SelectMaterial::new();
       // manager.materials.insert("select_material".to_string(),select_material);



        manager
    }

    pub fn get_texture(&self, name: &str) -> &Texture2D {
        self.textures
            .get(name)
            .unwrap_or_else(|| panic!("Texture '{}' nicht im AssetManager gefunden!", name))
    }

    pub fn get_material(&self, name: &str) -> &Material {
        self.materials
            .get(name)
            .unwrap_or_else(|| panic!("Material '{}' nicht im AssetManager gefunden!", name))
    }
}