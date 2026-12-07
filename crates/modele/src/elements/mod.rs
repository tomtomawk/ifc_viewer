//! Éléments hors murs : escaliers, terrain, cadrage, dalles et toits en pente ; genres
//! des éléments du projet (`genre`).
pub mod cadrage;
pub mod croquis_dalle;
pub mod generateur_vegetal;
pub mod dessin_vegetal;
pub mod composant;
pub mod vegetation;
pub mod piece;
pub mod escalier;
pub mod escalier_balance;
pub mod escalier_usage;
pub mod garde_corps_hote;
pub mod garde_corps;
pub mod genre;
pub mod modenature;
pub mod pente;
pub mod poutre;
pub mod site;
pub mod terre_plein;
pub mod terrain_couches;
#[cfg(test)]
mod tests_terre_plein_terrain;
