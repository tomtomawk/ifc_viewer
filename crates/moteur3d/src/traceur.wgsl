// Tracé de chemins progressif (voir traceur.rs) : un échantillon par pixel et par
// passe, ajouté à la somme du pixel ; image = moyenne, exposée, tons ACES, sRGB.

struct Reglages {
    inverse_vue_proj: mat4x4f,
    // direction vers le soleil, intensité
    soleil: vec4f,
    // couleur du sol (linéaire), intensité du ciel
    sol: vec4f,
    largeur: u32,
    hauteur: u32,
    // échantillons déjà accumulés (0 : image recommencée)
    echantillon: u32,
    rebonds: u32,
    exposition: f32,
    scene: u32,
    // exposition automatique : adaptée à la luminance de l'image (sinon fixe)
    expo_auto: u32,
    // passes du filtre à trous (1 à 3) : l'image affichée lit A (impair) ou B (2)
    passes_filtre: u32,
    sources: array<vec4f, 16>,
}

@group(0) @binding(0) var<uniform> r: Reglages;
// deux vec4 par nœud : min + premier (enfant ou triangle), max + nombre de triangles
@group(0) @binding(1) var<storage, read> noeuds: array<vec4f>;
// trois vec4 par triangle : sommets ; w du premier : couleur (sRGB + opacité), du
// second : matériau (rang + 1, 0 : aucun)
@group(0) @binding(2) var<storage, read> positions: array<vec4f>;
// normales des trois sommets (snorm8 × 3)
@group(0) @binding(3) var<storage, read> normales: array<vec4u>;
// douze vec4 par matériau : couleur (linéaire, négative : celle du sommet ; avec une
// texture : teinte sRGB), rugosité ; métal, transparence, émission, indice ; puis cinq
// cartes (couleur, relief ou normales, découpe, rugosité, émission), deux vec4 chacune : couche (négative :
// aucune), intensité (relief : profondeur en mm), drapeaux (1 inversion, 4 normales),
// rotation ; taille (mm), décalage (mm)
@group(0) @binding(4) var<storage, read> materiaux: array<vec4f>;
// par pixel (n pixels) : somme des échantillons [0, n) ; éclairage direct du premier
// impact (soleil, émission ; ciel pour un pixel de ciel), accumulé de même et gardé net
// [n, 2n)
@group(0) @binding(5) var<storage, read_write> cumul: array<vec4f>;
@group(0) @binding(6) var image: texture_storage_2d<rgba8unorm, write>;
// placement de la texture par triangle (origine, cosinus, sinus ; nuls : aucun)
@group(0) @binding(7) var<storage, read> places: array<vec4f>;
@group(0) @binding(8) var textures: texture_2d_array<f32>;
@group(0) @binding(9) var echantillonneur: sampler;
// éclairement indirect filtré, tampons alternés A [0, n) et B [n, 2n)
@group(0) @binding(10) var<storage, read_write> filtre: array<vec4f>;
// guide du débruitage, deux vec4 par pixel : normale (octaédrique), plan (n · p) et
// distance du premier impact (négative : ciel), écrits au premier échantillon ; somme
// des albedos et nombre (moyenne sur les mêmes échantillons que la couleur) ; puis
// moyenne géométrique de la luminance (exposition automatique) en 2n
@group(0) @binding(11) var<storage, read_write> guide: array<vec4f>;


var<workgroup> partage: array<f32, 256>;

const PI = 3.14159265;
// demi-angle apparent du soleil (élargi : pénombre visible)
const RAYON_SOLEIL = 0.012;
// plafond d'un échantillon (lucioles des reflets du soleil)
const PLAFOND = 30.0;

var<private> graine: u32;
// albédo du guide déjà ajouté pour l'échantillon en cours
var<private> guide_fait: bool;

fn pcg(v: u32) -> u32 {
    let s = v * 747796405u + 2891336453u;
    let w = ((s >> ((s >> 28u) + 4u)) ^ s) * 277803737u;
    return (w >> 22u) ^ w;
}

fn hasard() -> f32 {
    graine = pcg(graine);
    return f32(graine) / 4294967296.0;
}

fn repere(n: vec3f) -> mat3x3f {
    let s = select(-1.0, 1.0, n.z >= 0.0);
    let a = -1.0 / (s + n.z);
    let b = n.x * n.y * a;
    return mat3x3f(vec3f(1.0 + s * n.x * n.x * a, s * b, -s * n.x), vec3f(b, s + n.y * n.y * a, -n.y), n);
}

// direction répartie en cosinus autour de n
fn cosinus(n: vec3f) -> vec3f {
    let u = hasard();
    let phi = 2.0 * PI * hasard();
    let rr = sqrt(u);
    return normalize(repere(n) * vec3f(rr * cos(phi), rr * sin(phi), sqrt(max(0.0, 1.0 - u))));
}

// direction dans un cône de demi-angle `a` autour de d
fn cone(d: vec3f, a: f32) -> vec3f {
    let c = 1.0 - hasard() * (1.0 - cos(a));
    let s = sqrt(max(0.0, 1.0 - c * c));
    let phi = 2.0 * PI * hasard();
    return normalize(repere(d) * vec3f(s * cos(phi), s * sin(phi), c));
}

fn dans_sphere() -> vec3f {
    let z = hasard() * 2.0 - 1.0;
    let phi = 2.0 * PI * hasard();
    let s = sqrt(max(0.0, 1.0 - z * z));
    return vec3f(s * cos(phi), s * sin(phi), z) * pow(hasard(), 1.0 / 3.0);
}

fn lineaire(c: vec3f) -> vec3f {
    return select(pow((c + 0.055) / 1.055, vec3f(2.4)), c / 12.92, c <= vec3f(0.04045));
}

fn srgb(c: vec3f) -> vec3f {
    return select(1.055 * pow(c, vec3f(1.0 / 2.4)) - 0.055, c * 12.92, c <= vec3f(0.0031308));
}

fn aces(x: vec3f) -> vec3f {
    return clamp((x * (2.51 * x + 0.03)) / (x * (2.43 * x + 0.59) + 0.14), vec3f(0.0), vec3f(1.0));
}

fn couleur_soleil() -> vec3f {
    // rougit près de l'horizon
    return mix(vec3f(1.0, 0.5, 0.25), vec3f(1.0, 0.96, 0.9), smoothstep(0.0, 0.35, r.soleil.z)) * r.soleil.w * 6.0;
}

// ciel (sans le disque du soleil) ; sous l'horizon : sol éclairé
fn ciel(d: vec3f) -> vec3f {
    let s = r.soleil.xyz;
    let k = r.sol.w;
    let zenith = vec3f(0.22, 0.42, 0.85);
    let horizon = vec3f(0.72, 0.82, 0.95);
    if d.z < 0.0 {
        // sol diffus éclairé comme les faces de la scène, voilé vers l'horizon
        let eclaire = max(s.z, 0.0) * r.soleil.w * 3.0 + 0.8 * k;
        let voile = exp(d.z * 12.0);
        return mix(r.sol.xyz * eclaire, horizon * k * (0.25 + 0.75 * smoothstep(-0.1, 0.25, s.z)), voile * 0.7);
    }
    var c = mix(horizon, zenith, pow(d.z, 0.45));
    // halo autour du soleil, ciel plus sombre la nuit
    let halo = pow(max(dot(d, s), 0.0), 8.0) * 0.6 + pow(max(dot(d, s), 0.0), 64.0) * 2.0;
    c = c * (0.25 + 0.75 * smoothstep(-0.1, 0.25, s.z)) + couleur_soleil() * halo * 0.08;
    return c * k;
}

fn soleil_visible() -> bool {
    return r.soleil.z > 0.0 && r.soleil.w > 0.0;
}

struct Impact {
    t: f32,
    tri: u32,
    u: f32,
    v: f32,
}

fn triangle(o: vec3f, d: vec3f, k: u32, tmax: f32) -> vec3f {
    let p0 = positions[3u * k].xyz;
    let e1 = positions[3u * k + 1u].xyz - p0;
    let e2 = positions[3u * k + 2u].xyz - p0;
    let q = cross(d, e2);
    let det = dot(e1, q);
    if abs(det) < 1e-12 {
        return vec3f(-1.0);
    }
    let inv = 1.0 / det;
    let s = o - p0;
    let u = dot(s, q) * inv;
    if u < 0.0 || u > 1.0 {
        return vec3f(-1.0);
    }
    let rr = cross(s, e1);
    let v = dot(d, rr) * inv;
    if v < 0.0 || u + v > 1.0 {
        return vec3f(-1.0);
    }
    let t = dot(e2, rr) * inv;
    if t <= 1e-4 || t >= tmax {
        return vec3f(-1.0);
    }
    return vec3f(t, u, v);
}

fn boite(o: vec3f, inv: vec3f, n: u32, tmax: f32) -> f32 {
    let a = noeuds[2u * n].xyz;
    let b = noeuds[2u * n + 1u].xyz;
    let t1 = (a - o) * inv;
    let t2 = (b - o) * inv;
    let tn = max(max(min(t1.x, t2.x), min(t1.y, t2.y)), min(t1.z, t2.z));
    let tf = min(min(max(t1.x, t2.x), max(t1.y, t2.y)), max(t1.z, t2.z));
    if tf < max(tn, 0.0) || tn > tmax {
        return -1.0;
    }
    return max(tn, 0.0);
}

// part diffusante d'un vitrage selon sa rugosité (0 : verre clair, 1 : dépoli)
fn depoli(rugosite: f32) -> f32 {
    return smoothstep(0.2, 0.5, rugosite);
}

// Transmission d'une face : un vitrage a deux faces (solide Revit), la transparence du
// matériau vaut pour la vitre entière (racine carrée par face)
fn transparence(k: u32) -> f32 {
    let m = bitcast<u32>(positions[3u * k + 1u].w);
    let alpha = f32(bitcast<u32>(positions[3u * k].w) >> 24u) / 255.0;
    var t = 1.0 - alpha;
    if m > 0u {
        t = max(t, materiaux[12u * (m - 1u) + 1u].y);
    }
    return sqrt(t);
}

// Normale interpolée du triangle k aux coordonnées barycentriques (u, v).
fn normale_sommets(k: u32, u: f32, v: f32) -> vec3f {
    let p0 = positions[3u * k].xyz;
    let ng = normalize(cross(positions[3u * k + 1u].xyz - p0, positions[3u * k + 2u].xyz - p0));
    return normalize(normale(normales[k].x) * (1.0 - u - v) + normale(normales[k].y) * u + normale(normales[k].z) * v + ng * 1e-4);
}

// Point du triangle k retiré par la découpe de son matériau (noir : retiré), même seuil
// que le rendu par trame (`seuil_decoupe`) ; `empreinte` : largeur du rayon (m).
fn decoupe(k: u32, p: vec3f, u: f32, v: f32, empreinte: f32) -> bool {
    let m = bitcast<u32>(positions[3u * k + 1u].w);
    if m == 0u || materiaux[12u * (m - 1u) + 6u].x < 0.0 {
        return false;
    }
    let j = projection(k, p, normale_sommets(k, u, v), vec2f(u, v));
    let c = carte(m - 1u, 6u, j.uv, empreinte);
    let lod = c.w;
    let seuil = 0.5 * (1.0 - clamp((lod - 2.0) * 0.1, 0.0, 0.55));
    return mix(1.0, c.r, materiaux[12u * (m - 1u) + 6u].y) < seuil;
}

// premier triangle touché ; `ombre` : premier obstacle opaque, sans le plus proche ;
// `empreinte` : largeur du rayon à l'origine et par mètre parcouru (découpes)
fn tracer(o: vec3f, d: vec3f, tmax: f32, ombre: bool, empreinte: vec2f) -> Impact {
    var res = Impact(tmax, 0xffffffffu, 0.0, 0.0);
    let inv = 1.0 / select(d, vec3f(1e-12), abs(d) < vec3f(1e-12));
    var pile: array<u32, 40>;
    var h = 0u;
    pile[0] = 0u;
    h = 1u;
    while h > 0u {
        h -= 1u;
        let n = pile[h];
        if boite(o, inv, n, res.t) < 0.0 {
            continue;
        }
        let premier = bitcast<u32>(noeuds[2u * n].w);
        let compte = bitcast<u32>(noeuds[2u * n + 1u].w);
        if compte == 0u {
            if h + 2u <= 40u {
                // enfant le plus proche en dernier (traité d'abord)
                let tg = boite(o, inv, premier, res.t);
                let td = boite(o, inv, premier + 1u, res.t);
                if tg >= 0.0 && td >= 0.0 && tg < td {
                    pile[h] = premier + 1u;
                    pile[h + 1u] = premier;
                    h += 2u;
                } else {
                    if tg >= 0.0 {
                        pile[h] = premier;
                        h += 1u;
                    }
                    if td >= 0.0 {
                        pile[h] = premier + 1u;
                        h += 1u;
                    }
                }
            }
            continue;
        }
        for (var k = premier; k < premier + compte; k++) {
            let x = triangle(o, d, k, res.t);
            if x.x > 0.0 {
                if ombre && transparence(k) > 0.5 {
                    continue;
                }
                if decoupe(k, o + d * x.x, x.y, x.z, empreinte.x + x.x * empreinte.y) {
                    continue;
                }
                res = Impact(x.x, k, x.y, x.z);
                if ombre {
                    return res;
                }
            }
        }
    }
    return res;
}

// Projection des textures au point `p` du triangle `k` (scene.wgsl : `uv_place`) :
// coordonnées (mm) dans le plan de la face et axes du monde correspondants (relief).
struct Projection {
    uv: vec2f,
    u: vec3f,
    v: vec3f,
}

fn projection(k: u32, p: vec3f, nv: vec3f, bary: vec2f) -> Projection {
    let pl = places[k];
    if pl.w > 1.5 {
        let a = unpack2x16unorm(bitcast<u32>(pl.x));
        let b = unpack2x16unorm(bitcast<u32>(pl.y));
        let c = unpack2x16unorm(bitcast<u32>(pl.z));
        return Projection((a + bary.x * (b-a) + bary.y * (c-a)) * 1000.0, vec3f(1,0,0), vec3f(0,1,0));
    }
    // normale de projection : celle de la face si le placement est connu (orientée comme
    // celle des sommets), sinon celle des sommets
    var nuv = nv;
    let place = any(pl.zw != vec2f(0.0));
    if place {
        let p0 = positions[3u * k].xyz;
        let f = normalize(cross(positions[3u * k + 1u].xyz - p0, positions[3u * k + 2u].xyz - p0));
        nuv = select(-f, f, dot(f, nv) >= 0.0);
    }
    let horizontal = abs(nuv.z) > 0.7;
    let h = normalize(vec3f(-nuv.y, nuv.x, 0.0) + vec3f(1e-6, 0.0, 0.0));
    var eu = select(h, vec3f(1.0, 0.0, 0.0), horizontal);
    var ev = select(vec3f(0.0, 0.0, 1.0), vec3f(0.0, 1.0, 0.0), horizontal);
    var uvm = vec2f(dot(p, eu), dot(p, ev));
    if place {
        let e = uvm - pl.xy;
        uvm = vec2f(dot(e, pl.zw), dot(e, vec2f(-pl.w, pl.z)));
        let u2 = eu * pl.z + ev * pl.w;
        ev = ev * pl.z - eu * pl.w;
        eu = u2;
    }
    return Projection(uvm * 1000.0, eu, ev);
}

// Carte j (2 : couleur, 4 : relief, 6 : découpe, 8 : rugosité, 10 : émission) du matériau m au point uv (mm), niveau
// de mipmap selon l'empreinte du rayon (m) ; w : niveau.
fn carte(m: u32, j: u32, uv: vec2f, empreinte: f32) -> vec4f {
    let a = materiaux[12u * m + j];
    let b = materiaux[12u * m + j + 1u];
    let c = cos(a.w);
    let s = sin(a.w);
    let taille = max(b.xy, vec2f(1.0));
    let q = mat2x2f(c, -s, s, c) * (uv - b.zw) / taille;
    let niveau = clamp(log2(empreinte * 1000.0 / max(taille.x, taille.y) * 1024.0), 0.0, 10.0);
    var t = textureSampleLevel(textures, echantillonneur, vec2f(q.x, 1.0 - q.y), i32(a.x), niveau).rgb;
    if (u32(a.z + 0.5) & 1u) != 0u {
        t = 1.0 - t;
    }
    return vec4f(t, niveau);
}

// Normale perturbée par la carte de relief ou de normales du matériau m (scene.wgsl :
// pente de la hauteur sur un texel, ou normales dans le repère de la projection).
fn relief(m: u32, j: Projection, n: vec3f, empreinte: f32) -> vec3f {
    let a = materiaux[12u * m + 4u];
    if a.x < 0.0 {
        return n;
    }
    if (u32(a.z + 0.5) & 4u) != 0u {
        let t = carte(m, 4u, j.uv, empreinte).xyz * 2.0 - 1.0;
        return normalize(mix(n, normalize(j.u * t.x + j.v * t.y + n * max(t.z, 0.05)), clamp(a.y, 0.0, 1.0)));
    }
    let pas = max(materiaux[12u * m + 5u].xy, vec2f(1.0)) / 1024.0;
    let h0 = carte(m, 4u, j.uv, empreinte).r;
    let hx = carte(m, 4u, j.uv + vec2f(pas.x, 0.0), empreinte).r;
    let hy = carte(m, 4u, j.uv + vec2f(0.0, pas.y), empreinte).r;
    let gr = vec2f(hx - h0, hy - h0) / pas * a.y;
    return normalize(n - j.u * gr.x - j.v * gr.y);
}

fn guide_albedo_une_fois(i: u32, a: vec3f) {
    if !guide_fait {
        guide_fait = true;
        guide_albedo(i, a);
    }
}

fn guide_albedo(i: u32, a: vec3f) {
    var g = vec4f(a, 1.0);
    if r.echantillon > 0u {
        g += guide[2u * i + 1u];
    }
    guide[2u * i + 1u] = g;
}

fn albedo_moyen(i: u32) -> vec3f {
    let g = guide[2u * i + 1u];
    return max(g.rgb / max(g.w, 1.0), vec3f(0.02));
}

fn normale(v: u32) -> vec3f {
    let x = vec3f(f32(i32(v << 24u) >> 24u), f32(i32(v << 16u) >> 24u), f32(i32(v << 8u) >> 24u));
    return x / 127.0;
}

fn luminance(c: vec3f) -> f32 {
    return dot(c, vec3f(0.2126, 0.7152, 0.0722));
}

// Surface touchée par le rayon (o, d) : normales, matière et cartes de texture ;
// `empreinte` : largeur du rayon à l'origine et par mètre parcouru.
struct Surface {
    p: vec3f,
    // normale géométrique et normale d'ombrage, tournées vers le rayon
    ng: vec3f,
    n: vec3f,
    albedo: vec3f,
    rugosite: f32,
    metal: f32,
    indice: f32,
    // lumière émise (avant le facteur commun) : albédo × émission, ou image d'émission
    emission: vec3f,
}

fn surface(x: Impact, o: vec3f, d: vec3f, empreinte_rayon: vec2f) -> Surface {
    let k = x.tri;
    let p0 = positions[3u * k].xyz;
    let ng0 = normalize(cross(positions[3u * k + 1u].xyz - p0, positions[3u * k + 2u].xyz - p0));
    let nv = normale_sommets(k, x.u, x.v);
    var n = nv;
    let p = o + d * x.t;
    // faces tournées vers le rayon
    let ng = select(ng0, -ng0, dot(ng0, d) > 0.0);
    if dot(n, ng) < 0.0 {
        n = -n;
    }
    let brut = bitcast<u32>(positions[3u * k].w);
    var albedo = lineaire(vec3f(f32(brut & 255u), f32((brut >> 8u) & 255u), f32((brut >> 16u) & 255u)) / 255.0);
    var rugosite = 0.7;
    var metal = 0.0;
    var emission = 0.0;
    var indice = 1.5;
    var emission_couleur = vec3f(-1.0);
    let m = bitcast<u32>(positions[3u * k + 1u].w);
    if m > 0u {
        let a0 = materiaux[12u * (m - 1u)];
        let a1 = materiaux[12u * (m - 1u) + 1u];
        if a0.x >= 0.0 {
            albedo = a0.xyz;
        }
        rugosite = a0.w;
        let a2 = materiaux[12u * (m - 1u) + 2u];
        let empreinte = empreinte_rayon.x + x.t * empreinte_rayon.y;
        let j = projection(k, p, nv, vec2f(x.u, x.v));
        if a2.x >= 0.0 {
            albedo = mix(albedo, lineaire(carte(m - 1u, 2u, j.uv, empreinte).rgb * a0.rgb), a2.y);
        }
        n = relief(m - 1u, j, n, empreinte);
        // rugosité en image (scene.wgsl : mélange selon l'intensité)
        let a8 = materiaux[12u * (m - 1u) + 8u];
        if a8.x >= 0.0 {
            rugosite = clamp(mix(rugosite, carte(m - 1u, 8u, j.uv, empreinte).r, a8.y), 0.02, 1.0);
        }
        // émission en image : couleur de l'image à la place de l'albédo, luminance du
        // matériau (1 sans luminance, comme le rendu par trame)
        let a10 = materiaux[12u * (m - 1u) + 10u];
        if a10.x >= 0.0 {
            emission_couleur = lineaire(carte(m - 1u, 10u, j.uv, empreinte).rgb) * a10.y * select(1000.0, a1.z, a1.z > 0.0);
        }
        metal = a1.x;
        emission = a1.z;
        indice = max(a1.w, 1.0);
    }
    if emission_couleur.x < 0.0 {
        emission_couleur = albedo * emission;
    }
    return Surface(p, ng, n, albedo, rugosite, metal, indice, emission_couleur);
}

fn marge(p: vec3f) -> f32 {
    return max(1e-3, length(p) * 2e-6);
}

// Reflet d'une vitre vue directement, calculé à chaque échantillon (pas de tirage
// reflet / intérieur) et compté avec l'éclairage net : objets reflétés éclairés par le
// soleil (ombre comprise) et par le ciel (un rayon), sans rebond de plus ; vitrages
// rencontrés traversés (4 au plus : face intérieure d'une vitre, double vitrage), leur
// part opaque éclairée de même.
fn reflet(p: vec3f, ng: vec3f, n: vec3f, d: vec3f, rugosite: f32, empreinte: vec2f) -> vec3f {
    let brut = normalize(reflect(d, n) + dans_sphere() * rugosite * rugosite);
    let dir = select(reflect(d, ng), brut, dot(brut, ng) > 0.0);
    var o = p + ng * marge(p);
    var debit = vec3f(1.0);
    var c = vec3f(0.0);
    for (var traversee = 0u; traversee < 5u; traversee++) {
        var x = Impact(1e30, 0xffffffffu, 0.0, 0.0);
        if r.scene != 0u {
            x = tracer(o, dir, 1e30, false, empreinte);
        }
        if x.tri == 0xffffffffu {
            var ciel_vu = ciel(dir);
            if rugosite < 0.25 && soleil_visible() && dot(dir, r.soleil.xyz) > cos(RAYON_SOLEIL) {
                ciel_vu += couleur_soleil() / (PI * RAYON_SOLEIL * RAYON_SOLEIL) * 0.02;
            }
            return c + debit * ciel_vu;
        }
        let s = surface(x, o, dir, empreinte);
        let transp = transparence(x.tri);
        c += debit * (s.emission * (4.0 / 1000.0) + eclairer(s) * (1.0 - transp) * select(1.0, depoli(s.rugosite), transp > 0.0));
        if transp == 0.0 {
            break;
        }
        debit *= transp * mix(vec3f(1.0), s.albedo, 0.2);
        o = s.p - s.ng * marge(s.p);
    }
    return c;
}

// Éclairage d'une surface sans rebond de plus : soleil (ombre comprise) et ciel (un
// rayon, occultation par la scène).
fn eclairer(s: Surface) -> vec3f {
    var c = vec3f(0.0);
    let q = s.p + s.ng * marge(s.p);
    if soleil_visible() {
        let l = cone(r.soleil.xyz, RAYON_SOLEIL);
        let cl = dot(s.n, l);
        if cl > 0.0 && dot(s.ng, l) > 0.0 && tracer(q, l, 1e30, true, vec2f(0.0, 0.002)).tri == 0xffffffffu {
            c += s.albedo * couleur_soleil() * cl * 0.5;
        }
    }
    let dd = cosinus(s.n);
    if dot(dd, s.ng) > 0.0 && tracer(q, dd, 1e30, false, vec2f(0.0, 0.02)).tri == 0xffffffffu {
        c += s.albedo * ciel(dd);
    }
    return c;
}

@compute @workgroup_size(8, 8)
fn main(@builtin(global_invocation_id) id: vec3u) {
    if id.x >= r.largeur || id.y >= r.hauteur {
        return;
    }
    let i = id.y * r.largeur + id.x;
    graine = pcg(i ^ pcg(r.echantillon * 9781u + 1u));
    // rayon de la caméra par le pixel (sous-pixel au hasard : anticrénelage)
    let ndc = vec2f((f32(id.x) + hasard()) / f32(r.largeur) * 2.0 - 1.0, 1.0 - (f32(id.y) + hasard()) / f32(r.hauteur) * 2.0);
    let a = r.inverse_vue_proj * vec4f(ndc, -1.0, 1.0);
    let b = r.inverse_vue_proj * vec4f(ndc, 1.0, 1.0);
    var o = a.xyz / a.w;
    var d = normalize(b.xyz / b.w - o);
    // largeur d'un pixel en angle (empreinte du rayon de la caméra : distance × angle)
    let ndc2 = ndc + vec2f(0.0, 2.0 / f32(r.hauteur));
    let a2 = r.inverse_vue_proj * vec4f(ndc2, -1.0, 1.0);
    let b2 = r.inverse_vue_proj * vec4f(ndc2, 1.0, 1.0);
    let d2 = normalize(b2.xyz / b2.w - a2.xyz / a2.w);
    var etendue = max(acos(clamp(dot(d, d2), -1.0, 1.0)), 1e-5);
    // vue orthogonale : largeur constante du pixel
    var largeur = length(a2.xyz / a2.w - o);
    var debit = vec3f(1.0);
    var lumiere = vec3f(0.0);
    var lumiere_directe = vec3f(0.0);
    // dernier rebond spéculaire (ou rayon de la caméra) : le disque du soleil compte
    var miroir = true;
    // rayon primaire : de la caméra, à travers les vitrages traversés tout droit ; sa
    // première surface opaque (ou le ciel) guide le débruitage et garde son éclairage
    // direct net (l'intérieur vu à travers une baie n'est pas flouté comme la vitre)
    var primaire = true;
    guide_fait = false;
    // distance parcourue par le rayon primaire (guide)
    var parcours = 0.0;
    var rebond = 0u;
    // traversées de vitrage sans rebond : 8 au plus (double vitrage : 4 faces)
    for (var etape = 0u; etape <= r.rebonds + 8u && rebond <= r.rebonds; etape++) {
        var x = Impact(1e30, 0xffffffffu, 0.0, 0.0);
        if r.scene != 0u {
            x = tracer(o, d, 1e30, false, vec2f(largeur, etendue));
        }
        if x.tri == 0xffffffffu {
            if primaire {
                guide_albedo_une_fois(i, vec3f(1.0));
                if r.echantillon == 0u {
                    guide[2u * i] = vec4f(0.0, 0.0, 0.0, -1.0);
                }
            }
            var c = ciel(d);
            if miroir && soleil_visible() && dot(d, r.soleil.xyz) > cos(RAYON_SOLEIL) {
                c += couleur_soleil() / (PI * RAYON_SOLEIL * RAYON_SOLEIL) * 0.02;
            }
            lumiere += debit * c;
            if primaire {
                lumiere_directe = lumiere;
            }
            break;
        }
        let k = x.tri;
        let s = surface(x, o, d, vec2f(largeur, etendue));
        let p = s.p;
        let ng = s.ng;
        let n = s.n;
        let albedo = s.albedo;
        let rugosite = s.rugosite;
        let metal = s.metal;
        let indice = s.indice;
        let emission_couleur = s.emission;
        let transp = transparence(k);
        if primaire && transp == 0.0 {
            guide_albedo_une_fois(i, albedo);
            if r.echantillon == 0u {
                guide[2u * i] = vec4f(octaedre(n), dot(n, p), parcours + x.t);
            }
        }
        let ecart = marge(p);
        // luminance en cd/m² : 1000 cd/m² comme pleine luminosité du rendu par trame,
        // un peu au-dessus d'une face blanche au soleil
        lumiere += debit * emission_couleur * (4.0 / 1000.0);
        if primaire {
            lumiere_directe = lumiere;
        }
        // vitrage : la lumière traverse (teintée), un peu de reflet
        let cosi = max(dot(n, -d), 0.0);
        let rapport = (indice - 1.0) / (indice + 1.0);
        let f0 = mix(vec3f(rapport * rapport), albedo, metal);
        let fresnel = f0 + (1.0 - f0) * pow(1.0 - cosi, 5.0);
        // vitre vue directement : reflet ajouté à chaque échantillon pour sa part de
        // Fresnel (net, sans grain de tirage) ; le rayon continue derrière la vitre, où
        // le guide du débruitage est pris
        if transp > 0.0 && primaire {
            let part = luminance(fresnel);
            lumiere += debit * part * reflet(p, ng, n, d, rugosite, vec2f(largeur + x.t * etendue, etendue));
            debit *= 1.0 - part;
            // part diffusante de la vitre éclairée ici, le reste traverse : pas de
            // tirage vitre / intérieur
            // part non transmise : diffusante pour un verre dépoli (rugueux) seulement ;
            // verre clair : absorbée (pas de voile laiteux devant l'intérieur)
            lumiere += debit * (1.0 - transp) * depoli(rugosite) * eclairer(s);
            debit *= transp;
        } else if transp > 0.0 && hasard() < luminance(fresnel) {
            let dir = normalize(reflect(d, n) + dans_sphere() * rugosite * rugosite);
            d = select(reflect(d, ng), dir, dot(dir, ng) > 0.0);
            o = p + ng * ecart;
            miroir = rugosite < 0.25;
            rebond += 1u;
            continue;
        }
        var traverse = primaire;
        if transp > 0.0 && !primaire {
            if hasard() < transp {
                traverse = true;
            } else if hasard() >= depoli(rugosite) {
                // verre clair : la part non transmise est absorbée
                break;
            }
        }
        if transp > 0.0 && traverse {
            // traversée tout droit : ni rebond ni fin du rayon primaire
            debit *= mix(vec3f(1.0), albedo, 0.2);
            o = p - ng * ecart;
            parcours += x.t;
            continue;
        }
        let specularite = clamp(mix(luminance(fresnel) * (1.0 - 0.6 * rugosite), 1.0, metal), 0.0, 1.0);
        if transp == 0.0 && hasard() < specularite {
            let reflet = reflect(d, n);
            let dir = normalize(reflet + dans_sphere() * rugosite * rugosite);
            if dot(dir, ng) <= 0.0 {
                break;
            }
            debit *= mix(vec3f(1.0), albedo, metal);
            miroir = rugosite < 0.25;
            o = p + ng * ecart;
            d = dir;
        } else {
            // Sources locales : ombre bornée au segment vers la lampe.
            for (var k = 0; k < 16; k += 2) {
                let src = r.sources[k];
                if src.w <= 0.0 { break; }
                let rayon = src.xyz - p;
                let d2 = dot(rayon, rayon);
                if d2 >= src.w || d2 <= ecart * ecart { continue; }
                let distance = sqrt(d2);
                let l = rayon / distance;
                if dot(n, l) <= 0.0 || dot(ng, l) <= 0.0 { continue; }
                let obstacle = tracer(p + ng * ecart, l, distance - ecart, true, vec2f(0.0, 0.002));
                if obstacle.tri == 0xffffffffu {
                    let attenuation = (1.0 - smoothstep(0.5 * src.w, src.w, d2)) / max(d2, 0.04);
                    lumiere += debit * albedo * r.sources[k+1].rgb * (dot(n,l) * attenuation / 500.0);
                    if primaire { lumiere_directe = lumiere; }
                }
            }
            // soleil direct, rayon d'ombre vers un point du disque
            if soleil_visible() {
                let l = cone(r.soleil.xyz, RAYON_SOLEIL);
                let c = dot(n, l);
                if c > 0.0 && dot(ng, l) > 0.0 {
                    let obstacle = tracer(p + ng * ecart, l, 1e30, true, vec2f(0.0, 0.002));
                    if obstacle.tri == 0xffffffffu {
                        lumiere += debit * albedo * couleur_soleil() * c / PI * PI * 0.5;
                        if primaire {
                            lumiere_directe = lumiere;
                        }
                    }
                }
            }
            d = cosinus(n);
            if dot(d, ng) <= 0.0 {
                break;
            }
            debit *= albedo;
            miroir = false;
            // après un rebond diffus, détail de texture inutile
            etendue = max(etendue, 0.02);
            largeur = 0.0;
            o = p + ng * ecart;
        }
        primaire = false;
        rebond += 1u;
        // roulette russe après deux rebonds
        if rebond >= 3u {
            let q = clamp(max(debit.x, max(debit.y, debit.z)), 0.05, 0.95);
            if hasard() > q {
                break;
            }
            debit /= q;
        }
    }
    // rayon primaire perdu dans trop de vitrages : guide comme pour le ciel
    if !guide_fait {
        guide_albedo(i, vec3f(1.0));
        if r.echantillon == 0u {
            guide[2u * i] = vec4f(0.0, 0.0, 0.0, -1.0);
        }
        lumiere_directe = lumiere;
    }
    let dir = min(lumiere_directe, vec3f(PLAFOND));
    lumiere = dir + min(lumiere - lumiere_directe, vec3f(PLAFOND));
    var s = vec4f(lumiere, 1.0);
    var sd = vec4f(dir, 1.0);
    if r.echantillon > 0u {
        s += cumul[i];
        sd += cumul[pixels() + i];
    }
    cumul[i] = s;
    cumul[pixels() + i] = sd;
}

// Débruitage : filtre à trous (Dammertz et al. 2010, base de SVGF), noyau 5 × 5 de
// spline B3 aux pas 1, 2 puis 4 (rayon effectif 16 pixels), appliqué à l'éclairement
// indirect seul (couleur sans le direct, divisée par l'albedo : textures et ombres du
// soleil restent nettes), arrêté par la normale et l'écart au plan de la face.

// normale unitaire en deux composantes (projection octaédrique) et retour
fn octaedre(n: vec3f) -> vec2f {
    let p = n.xy / (abs(n.x) + abs(n.y) + abs(n.z));
    if n.z >= 0.0 {
        return p;
    }
    return (1.0 - abs(p.yx)) * select(vec2f(-1.0), vec2f(1.0), p >= vec2f(0.0));
}

fn depli_octaedre(e: vec2f) -> vec3f {
    var n = vec3f(e, 1.0 - abs(e.x) - abs(e.y));
    if n.z < 0.0 {
        n = vec3f((1.0 - abs(n.yx)) * select(vec2f(-1.0), vec2f(1.0), n.xy >= vec2f(0.0)), n.z);
    }
    return normalize(n);
}

fn pixels() -> u32 {
    return r.largeur * r.hauteur;
}

// éclairement indirect du pixel j : source (0), tampon A (1) ou B (2)
fn indirect(source: u32, j: u32) -> vec3f {
    if source == 1u {
        return filtre[j].xyz;
    }
    if source == 2u {
        return filtre[pixels() + j].xyz;
    }
    let s = cumul[j];
    let n = max(s.w, 1.0);
    return max(s.xyz - cumul[pixels() + j].xyz, vec3f(0.0)) / n / albedo_moyen(j);
}

fn a_trous(id: vec3u, source: u32, cible: u32, pas: i32) {
    if id.x >= r.largeur || id.y >= r.hauteur {
        return;
    }
    let i = id.y * r.largeur + id.x;
    let g0 = guide[2u * i];
    var c = indirect(source, i);
    if g0.w > 0.0 {
        let n0 = depli_octaedre(g0.xy);
        let noyau = array<f32, 5>(0.0625, 0.25, 0.375, 0.25, 0.0625);
        var total = vec3f(0.0);
        var poids = 0.0;
        for (var dy = -2; dy <= 2; dy++) {
            for (var dx = -2; dx <= 2; dx++) {
                let q = vec2i(id.xy) + vec2i(dx, dy) * pas;
                if q.x < 0 || q.y < 0 || q.x >= i32(r.largeur) || q.y >= i32(r.hauteur) {
                    continue;
                }
                let j = u32(q.y) * r.largeur + u32(q.x);
                let h0 = guide[2u * j];
                if h0.w <= 0.0 {
                    continue;
                }
                // écart des plans des faces (et non des distances à l'œil : une face
                // vue en biais change vite de distance d'un pixel à l'autre) ; plans
                // comparables car les normales sont proches (poids de la normale)
                let plan = abs(h0.z - g0.z);
                let w = noyau[dx + 2] * noyau[dy + 2]
                    * pow(max(dot(depli_octaedre(h0.xy), n0), 0.0), 64.0)
                    * exp(-plan / (0.002 * g0.w + 1e-4));
                total += w * indirect(source, j);
                poids += w;
            }
        }
        if poids > 0.0 {
            c = total / poids;
        }
    }
    let k = select(0u, 1u, cible == 2u) * pixels() + i;
    filtre[k] = vec4f(c, 1.0);
}

@compute @workgroup_size(8, 8)
fn a_trous_1(@builtin(global_invocation_id) id: vec3u) {
    a_trous(id, 0u, 1u, 1);
}

@compute @workgroup_size(8, 8)
fn a_trous_2(@builtin(global_invocation_id) id: vec3u) {
    a_trous(id, 1u, 2u, 2);
}

@compute @workgroup_size(8, 8)
fn a_trous_3(@builtin(global_invocation_id) id: vec3u) {
    a_trous(id, 2u, 1u, 4);
}

// Image affichée : direct + albedo × indirect filtré, exposée, tons ACES, sRGB.
@compute @workgroup_size(8, 8)
fn afficher(@builtin(global_invocation_id) id: vec3u) {
    if id.x >= r.largeur || id.y >= r.hauteur {
        return;
    }
    let i = id.y * r.largeur + id.x;
    let s = cumul[i];
    var c = s.xyz / max(s.w, 1.0);
    if guide[2u * i].w > 0.0 {
        let source = select(1u, 2u, r.passes_filtre == 2u);
        c = cumul[pixels() + i].xyz / max(s.w, 1.0) + albedo_moyen(i) * indirect(source, i);
    }
    var k = r.exposition;
    if r.expo_auto != 0u {
        // gris moyen à 0,18 ; jamais plus sombre que l'exposition de l'extérieur au
        // soleil, 4 IL de plus au plus (intérieur éclairé par les baies)
        k = clamp(0.18 / max(guide[2u * pixels()].x, 1e-6), r.exposition, r.exposition * 16.0);
    }
    textureStore(image, vec2i(id.xy), vec4f(srgb(aces(c * k)), 1.0));
}

// Moyenne géométrique de la luminance sur une grille de 64 × 64 pixels (un groupe).
@compute @workgroup_size(256)
fn mesurer(@builtin(local_invocation_index) l: u32) {
    var somme_log = 0.0;
    for (var k = 0u; k < 16u; k++) {
        let g = l * 16u + k;
        let x = min(((g % 64u) * 2u + 1u) * r.largeur / 128u, r.largeur - 1u);
        let y = min(((g / 64u) * 2u + 1u) * r.hauteur / 128u, r.hauteur - 1u);
        let s = cumul[y * r.largeur + x];
        somme_log += log(luminance(s.xyz / max(s.w, 1.0)) + 1e-4);
    }
    partage[l] = somme_log;
    workgroupBarrier();
    for (var pas = 128u; pas > 0u; pas >>= 1u) {
        if l < pas {
            partage[l] += partage[l + pas];
        }
        workgroupBarrier();
    }
    if l == 0u {
        guide[2u * pixels()] = vec4f(exp(partage[0] / 4096.0));
    }
}
