//! Attributs GPU du motif, du placement partagé avec le matériau et du rang d'apparence.

/// Un sommet du tampon des motifs : motif, placement (x, y, cos, sin), rang
/// d'apparence + 1 (0 : aucune). Autant de sommets que le plus long des tableaux.
pub(crate) fn sommets(motifs: &[[u8; 4]], placements: &[[f32; 4]], rangs: &[u32]) -> Vec<[[u8; 4]; 6]> {
    (0..motifs.len().max(rangs.len()))
        .map(|i| {
            let motif = motifs.get(i).copied().unwrap_or_default();
            let [x, y, cos, sin] = placements.get(i).copied().unwrap_or_default().map(f32::to_ne_bytes);
            let rang = rangs.get(i).map_or(0, |r| r.wrapping_add(1)).to_ne_bytes();
            [motif, x, y, cos, sin, rang]
        })
        .collect()
}
