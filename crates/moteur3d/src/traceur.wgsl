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
    _r0: u32,
    _r1: u32,
}

@group(0) @binding(0) var<uniform> r: Reglages;
// deux vec4 par nœud : min + premier (enfant ou triangle), max + nombre de triangles
@group(0) @binding(1) var<storage, read> noeuds: array<vec4f>;
// trois vec4 par triangle : sommets ; w du premier : couleur (sRGB + opacité), du
// second : matériau (rang + 1, 0 : aucun)
@group(0) @binding(2) var<storage, read> positions: array<vec4f>;
// normales des trois sommets (snorm8 × 3)
@group(0) @binding(3) var<storage, read> normales: array<vec4u>;
// quatre vec4 par matériau : couleur (linéaire, négative : celle du sommet ; avec une
// texture : teinte sRGB), rugosité ; métal, transparence, émission ; texture : couche
// (négative : aucune), intensité, inversion, rotation ; taille (mm), décalage (mm)
@group(0) @binding(4) var<storage, read> materiaux: array<vec4f>;
@group(0) @binding(5) var<storage, read_write> somme: array<vec4f>;
@group(0) @binding(6) var image: texture_storage_2d<rgba8unorm, write>;
// placement de la texture par triangle (origine, cosinus, sinus ; nuls : aucun)
@group(0) @binding(7) var<storage, read> places: array<vec4f>;
@group(0) @binding(8) var textures: texture_2d_array<f32>;
@group(0) @binding(9) var echantillonneur: sampler;
// guide du débruitage, deux vec4 par pixel : normale et distance du premier impact
// (négative : ciel), écrites au premier échantillon ; somme des albedos et nombre
// (moyenne sur les mêmes échantillons que la couleur)
@group(0) @binding(10) var<storage, read_write> guide: array<vec4f>;

const PI = 3.14159265;
// demi-angle apparent du soleil (élargi : pénombre visible)
const RAYON_SOLEIL = 0.012;
// plafond d'un échantillon (lucioles des reflets du soleil)
const PLAFOND = 30.0;

var<private> graine: u32;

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

fn transparence(k: u32) -> f32 {
    let m = bitcast<u32>(positions[3u * k + 1u].w);
    let alpha = f32(bitcast<u32>(positions[3u * k].w) >> 24u) / 255.0;
    var t = 1.0 - alpha;
    if m > 0u {
        t = max(t, materiaux[4u * (m - 1u) + 1u].y);
    }
    return t;
}

// premier triangle touché ; `ombre` : premier obstacle opaque, sans le plus proche
fn tracer(o: vec3f, d: vec3f, tmax: f32, ombre: bool) -> Impact {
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
                res = Impact(x.x, k, x.y, x.z);
                if ombre {
                    return res;
                }
            }
        }
    }
    return res;
}

// Couleur (linéaire) de la carte de couleur du matériau `m` au point `p` du triangle `k`,
// projection et calage du rendu par trame (scene.wgsl : `uv_place`, `carte`) ;
// `empreinte` : largeur du rayon au point (m), pour le niveau de mipmap.
fn couleur_texture(k: u32, m: u32, p: vec3f, nv: vec3f, empreinte: f32) -> vec3f {
    let a0 = materiaux[4u * m];
    let a2 = materiaux[4u * m + 2u];
    let a3 = materiaux[4u * m + 3u];
    let pl = places[k];
    // normale de projection : celle de la face si le placement est connu (orientée comme
    // celle des sommets), sinon celle des sommets
    var nuv = nv;
    if any(pl.zw != vec2f(0.0)) {
        let p0 = positions[3u * k].xyz;
        let f = normalize(cross(positions[3u * k + 1u].xyz - p0, positions[3u * k + 2u].xyz - p0));
        nuv = select(-f, f, dot(f, nv) >= 0.0);
    }
    var uvm = select(vec2f(dot(p, normalize(vec3f(-nuv.y, nuv.x, 0.0) + vec3f(1e-6, 0.0, 0.0))), p.z), p.xy, abs(nuv.z) > 0.7);
    if any(pl.zw != vec2f(0.0)) {
        let e = uvm - pl.xy;
        uvm = vec2f(dot(e, pl.zw), dot(e, vec2f(-pl.w, pl.z)));
    }
    let uv = uvm * 1000.0;
    let c = cos(a2.w);
    let s = sin(a2.w);
    let taille = max(a3.xy, vec2f(1.0));
    let q = mat2x2f(c, -s, s, c) * (uv - a3.zw) / taille;
    let niveau = clamp(log2(empreinte * 1000.0 / max(taille.x, taille.y) * 1024.0), 0.0, 10.0);
    var t = textureSampleLevel(textures, echantillonneur, vec2f(q.x, 1.0 - q.y), i32(a2.x), niveau).rgb;
    if a2.z > 0.5 {
        t = 1.0 - t;
    }
    return lineaire(t * a0.rgb);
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
    // dernier rebond spéculaire (ou rayon de la caméra) : le disque du soleil compte
    var miroir = true;
    for (var rebond = 0u; rebond <= r.rebonds; rebond++) {
        var x = Impact(1e30, 0xffffffffu, 0.0, 0.0);
        if r.scene != 0u {
            x = tracer(o, d, 1e30, false);
        }
        if x.tri == 0xffffffffu {
            if rebond == 0u {
                guide_albedo(i, vec3f(1.0));
                if r.echantillon == 0u {
                    guide[2u * i] = vec4f(0.0, 0.0, 0.0, -1.0);
                }
            }
            var c = ciel(d);
            if miroir && soleil_visible() && dot(d, r.soleil.xyz) > cos(RAYON_SOLEIL) {
                c += couleur_soleil() / (PI * RAYON_SOLEIL * RAYON_SOLEIL) * 0.02;
            }
            lumiere += debit * c;
            break;
        }
        let k = x.tri;
        let p0 = positions[3u * k].xyz;
        let ng0 = normalize(cross(positions[3u * k + 1u].xyz - p0, positions[3u * k + 2u].xyz - p0));
        let w = 1.0 - x.u - x.v;
        let nv = normalize(normale(normales[k].x) * w + normale(normales[k].y) * x.u + normale(normales[k].z) * x.v + ng0 * 1e-4);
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
        let m = bitcast<u32>(positions[3u * k + 1u].w);
        if m > 0u {
            let a0 = materiaux[4u * (m - 1u)];
            let a1 = materiaux[4u * (m - 1u) + 1u];
            if a0.x >= 0.0 {
                albedo = a0.xyz;
            }
            rugosite = a0.w;
            let a2 = materiaux[4u * (m - 1u) + 2u];
            if a2.x >= 0.0 {
                albedo = mix(albedo, couleur_texture(k, m - 1u, p, nv, largeur + x.t * etendue), a2.y);
            }
            metal = a1.x;
            emission = a1.z;
        }
        let transp = transparence(k);
        if rebond == 0u {
            // vitrage : rien à séparer (la couleur vient de ce qui est derrière)
            guide_albedo(i, select(albedo, vec3f(1.0), transp > 0.0));
            if r.echantillon == 0u {
                guide[2u * i] = vec4f(n, x.t);
            }
        }
        let ecart = max(1e-3, length(p) * 2e-6);
        lumiere += debit * albedo * emission * 4.0;
        // vitrage : la lumière traverse (teintée), un peu de reflet
        let cosi = max(dot(n, -d), 0.0);
        let f0 = mix(vec3f(0.04), albedo, metal);
        let fresnel = f0 + (1.0 - f0) * pow(1.0 - cosi, 5.0);
        if transp > 0.0 && hasard() < transp * (1.0 - luminance(fresnel)) {
            debit *= mix(vec3f(1.0), albedo, 0.35);
            o = p - ng * ecart;
            continue;
        }
        let specularite = clamp(mix(luminance(fresnel) * (1.0 - 0.6 * rugosite), 1.0, metal), 0.0, 1.0);
        if hasard() < specularite {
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
            // soleil direct, rayon d'ombre vers un point du disque
            if soleil_visible() {
                let l = cone(r.soleil.xyz, RAYON_SOLEIL);
                let c = dot(n, l);
                if c > 0.0 && dot(ng, l) > 0.0 {
                    let obstacle = tracer(p + ng * ecart, l, 1e30, true);
                    if obstacle.tri == 0xffffffffu {
                        lumiere += debit * albedo * couleur_soleil() * c / PI * PI * 0.5;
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
        // roulette russe après deux rebonds
        if rebond >= 2u {
            let q = clamp(max(debit.x, max(debit.y, debit.z)), 0.05, 0.95);
            if hasard() > q {
                break;
            }
            debit /= q;
        }
    }
    lumiere = min(lumiere, vec3f(PLAFOND));
    var s = vec4f(lumiere, 1.0);
    if r.echantillon > 0u {
        s += somme[i];
    }
    somme[i] = s;
}

// Image affichée : moyenne des échantillons, débruitée tant qu'ils sont peu nombreux.
// Filtre bilatéral 7 × 7 sur l'éclairement (couleur divisée par l'albedo : les
// textures restent nettes), arrêté par les écarts de normale et de distance ; sa
// largeur décroît avec le nombre d'échantillons (nulle au-delà de 600 environ).
@compute @workgroup_size(8, 8)
fn debruiter(@builtin(global_invocation_id) id: vec3u) {
    if id.x >= r.largeur || id.y >= r.hauteur {
        return;
    }
    let i = id.y * r.largeur + id.x;
    let s = somme[i];
    var c = s.xyz / s.w;
    let g0 = guide[2u * i];
    let sigma = 2.5 * min(sqrt(16.0 / s.w), 1.0);
    if g0.w > 0.0 && sigma > 0.35 {
        let a = albedo_moyen(i);
        var total = vec3f(0.0);
        var poids = 0.0;
        for (var dy = -3; dy <= 3; dy++) {
            for (var dx = -3; dx <= 3; dx++) {
                let q = vec2i(id.xy) + vec2i(dx, dy);
                if q.x < 0 || q.y < 0 || q.x >= i32(r.largeur) || q.y >= i32(r.hauteur) {
                    continue;
                }
                let j = u32(q.y) * r.largeur + u32(q.x);
                let h0 = guide[2u * j];
                if h0.w <= 0.0 {
                    continue;
                }
                let ecart = f32(abs(dx) + abs(dy));
                let w = exp(-f32(dx * dx + dy * dy) / (2.0 * sigma * sigma))
                    * pow(max(dot(h0.xyz, g0.xyz), 0.0), 64.0)
                    * exp(-abs(h0.w - g0.w) / (0.02 * g0.w * ecart + 1e-4));
                let sj = somme[j];
                total += w * (sj.xyz / sj.w) / albedo_moyen(j);
                poids += w;
            }
        }
        if poids > 0.0 {
            c = a * total / poids;
        }
    }
    textureStore(image, vec2i(id.xy), vec4f(srgb(aces(c * r.exposition)), 1.0));
}
