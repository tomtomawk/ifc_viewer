//! Constantes partagées entre le calcul des scènes et le rendu.

/// Apparences de matériaux d'une scène dont le rang est codé dans l'alpha des couleurs
/// de rendu (128 + rang, 254 au plus). Le moteur n'a pas de limite propre : un appelant
/// qui passe les rangs à part (`Renderer::upload_sommets`) n'est pas concerné.
pub const MAX_APPARENCES: usize = 127;

/// Rang d'apparence d'un sommet qui n'en porte pas (`Scene::rangs_apparence`).
pub const SANS_APPARENCE: u32 = u32::MAX;

/// Familles de traits des motifs de surface d'une scène au plus (rendu 3D : tableau du
/// shader, trois `vec4` par famille).
pub const FAMILLES_MOTIFS_MAX: usize = 96;
