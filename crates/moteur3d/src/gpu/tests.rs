#[test]
fn shader_occlusion_valide() {
    use eframe::wgpu::naga;
    let source = format!("{}{}", super::COMMUN, super::AO);
    let module = naga::front::wgsl::parse_str(&source).unwrap_or_else(|e| panic!("{}", e.emit_to_string(&source)));
    naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::all()).validate(&module).unwrap_or_else(|e| panic!("{e:?}"));
}

/// Le shader de la scène (avec les apparences) se lit et se valide.
#[test]
fn shader_scene_valide() {
    use eframe::wgpu::naga;
    let source = format!("{}{}", super::COMMUN, super::SCENE);
    let module = naga::front::wgsl::parse_str(&source).unwrap_or_else(|e| panic!("{}", e.emit_to_string(&source)));
    naga::valid::Validator::new(naga::valid::ValidationFlags::all(), naga::valid::Capabilities::all()).validate(&module).unwrap_or_else(|e| panic!("{e:?}"));
}
