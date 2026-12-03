//! Enregistrement v0 d'une source RVT ouverte, sans modifier le fichier Revit.
use modele::Projet;
use std::path::{Path, PathBuf};
#[cfg(test)]
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::SystemTime;
use web_time::Instant;

/// Extensions proposées pour les documents natifs JSON.
pub const EXTENSION_PROJET: &str = "bem";
pub const EXTENSION_FAMILLE: &str = "bef";

pub fn extension_projet(chemin: &Path) -> bool {
    chemin.extension().is_some_and(|e| e.eq_ignore_ascii_case(EXTENSION_PROJET))
}

pub fn fichier_famille(chemin: &Path) -> bool {
    chemin.extension().is_some_and(|e| e.eq_ignore_ascii_case(EXTENSION_FAMILLE))
}

#[derive(Clone)]
pub struct SourceRvt {
    pub chemin: PathBuf,
    octets: u64,
    modifie: SystemTime,
}

impl SourceRvt {
    pub fn ouvrir(chemin: &Path) -> Result<Self, String> {
        let chemin = chemin.canonicalize().map_err(|e| format!("Source RVT inaccessible : {e}"))?;
        let meta = chemin.metadata().map_err(|e| e.to_string())?;
        let modifie = meta.modified().map_err(|e| e.to_string())?;
        Ok(Self { chemin, octets: meta.len(), modifie })
    }

    fn verifier(&self) -> Result<(), String> {
        let actuel = Self::ouvrir(&self.chemin)?;
        if actuel.octets != self.octets || actuel.modifie != self.modifie {
            return Err("Le fichier RVT a changé sur disque depuis son ouverture. Rouvrez-le avant de l’enregistrer en v0.".into());
        }
        Ok(())
    }
}

#[derive(Debug)]
pub struct Bilan {
    pub chemin: PathBuf,
    pub rapport: Result<PathBuf, String>,
    pub murs: usize,
    pub importes: usize,
}

/// Prépare intégralement le fichier avant de remplacer une éventuelle sauvegarde.
pub fn ecrire_atomique(chemin: &Path, contenu: &[u8]) -> Result<(), String> {
    use std::io::Write;
    let nom = chemin.file_name().ok_or("Nom du fichier de destination invalide.")?.to_string_lossy();
    let temporaire = chemin.with_file_name(format!(".{nom}.{}.tmp", noyau::uuid::uuid()));
    let mut fichier = std::fs::OpenOptions::new().write(true).create_new(true).open(&temporaire).map_err(|e| format!("Création impossible de {} : {e}", temporaire.display()))?;
    let resultat = fichier.write_all(contenu).and_then(|_| fichier.sync_all());
    drop(fichier);
    if let Err(e) = resultat {
        let _ = std::fs::remove_file(&temporaire);
        return Err(format!("Écriture impossible : {e}"));
    }
    if let Err(e) = std::fs::rename(&temporaire,chemin) {
        let _ = std::fs::remove_file(&temporaire);
        return Err(format!("Remplacement impossible de {} : {e}", chemin.display()));
    }
    Ok(())
}

pub fn enregistrer_rvt(source: &SourceRvt, sortie: &Path, progress: &dyn Fn(String)) -> Result<Bilan, String> {
    if !extension_projet(sortie) {
        return Err("La destination doit être un fichier .bem.".into());
    }
    if sortie.canonicalize().ok().as_ref() == Some(&source.chemin) {
        return Err("Le fichier Revit source ne peut pas être remplacé.".into());
    }
    source.verifier()?;
    let debut = Instant::now();
    progress("Conversion du projet Revit vers le modèle natif v0…".into());
    let (projet, mesures) = crate::depuis_rvt::convertir(&source.chemin,progress)?;
    source.verifier()?;
    progress("Préparation du fichier natif v0…".into());
    let json = projet.json()?;
    let relu = Projet::lire_json(&json)?;
    if relu.murs.len() != projet.murs.len() || relu.importes.len() != projet.importes.len() {
        return Err("Le contrôle du fichier natif a échoué ; la destination est conservée.".into());
    }
    let rapport = crate::rapport::markdown(&projet,&mesures,debut.elapsed().as_secs_f64());
    progress(format!("Enregistrement de {}…",sortie.display()));
    ecrire_atomique(sortie,json.as_bytes())?;
    let chemin_rapport = sortie.with_extension("rapport.md");
    let rapport = ecrire_atomique(&chemin_rapport,rapport.as_bytes()).map(|_| chemin_rapport);
    Ok(Bilan { chemin: sortie.to_path_buf(), rapport, murs: projet.murs.len(), importes: projet.importes.len() })
}

/// Valide et remplace un fichier natif sans écriture partielle.
pub fn enregistrer_natif(p: &Projet, chemin: &Path) -> Result<(), String> {
    if !extension_projet(chemin) {return Err("Un projet natif doit être enregistré dans un fichier .bem.".into());}
    p.verifier()?;
    let json=p.json()?;
    Projet::lire_json(&json)?;
    ecrire_atomique(chemin,json.as_bytes())
}
/// Copie de récupération voisine du projet, enregistrée au format natif.
pub fn chemin_recuperation(chemin: &Path) -> PathBuf {
    chemin.with_extension(format!("recuperation.{EXTENSION_PROJET}"))
}
/// Copies de récupération en attente : rang de la dernière demande par fichier (une
/// demande plus ancienne, ou suivie d'un effacement, n'est pas écrite) et verrou tenu
/// pendant chaque écriture ou effacement.
struct Recuperations {
    rangs: std::sync::Mutex<std::collections::HashMap<PathBuf, u64>>,
    fichier: std::sync::Mutex<()>,
    envoi: std::sync::Mutex<std::sync::mpsc::Sender<(u64, Projet, PathBuf)>>,
}

fn recuperations() -> &'static Recuperations {
    static R: std::sync::OnceLock<Recuperations> = std::sync::OnceLock::new();
    R.get_or_init(|| {
        let (envoi, reception) = std::sync::mpsc::channel::<(u64, Projet, PathBuf)>();
        // wasm32 : pas de fil d'écriture ni de fichier local ; `recuperer_plus_tard` n'écrit rien
        #[cfg(target_arch = "wasm32")]
        drop(reception);
        #[cfg(not(target_arch = "wasm32"))]
        std::thread::spawn(move || {
            while let Ok(premiere) = reception.recv() {
                // plusieurs demandes en attente : seule la dernière de chaque fichier compte
                let mut demandes = vec![premiere];
                demandes.extend(reception.try_iter());
                for (rang, projet, chemin) in demandes {
                    let r = recuperations();
                    let _verrou = r.fichier.lock().unwrap_or_else(|e| e.into_inner());
                    if r.rangs.lock().unwrap_or_else(|e| e.into_inner()).get(&chemin) != Some(&rang) { continue; }
                    let copie = chemin_recuperation(&chemin);
                    if let Err(e) = enregistrer_natif(&projet, &copie) {
                        *erreurs().lock().unwrap_or_else(|e| e.into_inner()) = Some(format!("Copie de récupération non écrite ({}) : {e}", copie.display()));
                    }
                }
            }
        });
        Recuperations { rangs: Default::default(), fichier: Default::default(), envoi: std::sync::Mutex::new(envoi) }
    })
}

/// Dernier échec d'écriture d'une copie de récupération, pas encore lu.
fn erreurs() -> &'static std::sync::Mutex<Option<String>> {
    static E: std::sync::OnceLock<std::sync::Mutex<Option<String>>> = std::sync::OnceLock::new();
    E.get_or_init(Default::default)
}

/// Échec de la dernière copie de récupération écrite en arrière-plan, à montrer à
/// l'utilisateur (lu une seule fois).
pub fn erreur_recuperation() -> Option<String> {
    erreurs().lock().unwrap_or_else(|e| e.into_inner()).take()
}

fn rang_suivant(chemin: &Path) -> u64 {
    let mut rangs = recuperations().rangs.lock().unwrap_or_else(|e| e.into_inner());
    let rang = rangs.entry(chemin.to_path_buf()).or_insert(0);
    *rang += 1;
    *rang
}

/// Demande l'écriture de la copie de récupération, faite en arrière-plan : la
/// modification en cours ne l'attend pas.
pub fn recuperer_plus_tard(p: &Projet, chemin: &Path) -> Result<(),String> {
    // navigateur : pas de copie de récupération tant qu'il n'y a pas de stockage local (W3)
    if cfg!(target_arch = "wasm32") { return Ok(()); }
    let rang = rang_suivant(chemin);
    recuperations().envoi.lock().unwrap_or_else(|e| e.into_inner()).send((rang, p.clone(), chemin.to_path_buf())).map_err(|e| e.to_string())
}

/// Efface la copie de récupération ; une écriture encore en attente est abandonnée,
/// une écriture en cours est attendue.
pub fn effacer_recuperation(chemin: &Path) {
    rang_suivant(chemin);
    let _verrou = recuperations().fichier.lock().unwrap_or_else(|e| e.into_inner());
    let _=std::fs::remove_file(chemin_recuperation(chemin));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn projet_bem_et_famille_bef() {
        let dir = dossier();
        let chemin = dir.join("Maison.BEM");
        let projet = Projet::nouveau("Maison");
        enregistrer_natif(&projet, &chemin).unwrap();
        let relu = Projet::lire_json(&std::fs::read_to_string(&chemin).unwrap()).unwrap();
        assert_eq!(relu.identite, projet.identite);
        assert!(extension_projet(Path::new("Maison.bem")));
        assert!(!extension_projet(Path::new("Maison.json")));
        assert!(!extension_projet(Path::new("Fenêtre.bef")));
        assert!(fichier_famille(Path::new("Fenêtre.BEF")));
        assert!(!fichier_famille(Path::new("Fenêtre.json")));
        assert!(!fichier_famille(Path::new("Maison.bem")));
        std::fs::remove_file(chemin).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn copie_de_recuperation_ecrite_et_relue_en_bem() {
        let dir = dossier();
        let chemin = dir.join("Maison.BEM");
        let copie = dir.join("Maison.recuperation.bem");
        let mut projet = Projet::nouveau("Maison");
        enregistrer_natif(&projet, &chemin).unwrap();
        let original = std::fs::read(&chemin).unwrap();
        projet.nom = "Maison modifiée".into();

        recuperer_plus_tard(&projet, &chemin).unwrap();
        let debut = Instant::now();
        while !copie.exists() {
            assert!(debut.elapsed().as_secs() < 10, "copie de récupération absente");
            std::thread::sleep(std::time::Duration::from_millis(20));
        }

        let relu = Projet::lire_json(&std::fs::read_to_string(&copie).unwrap()).unwrap();
        assert_eq!(relu.identite, projet.identite);
        assert_eq!(relu.nom, projet.nom);
        effacer_recuperation(&chemin);
        assert!(!copie.exists());
        assert_eq!(std::fs::read(&chemin).unwrap(), original);
        std::fs::remove_file(chemin).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }

    /// L'échec d'une copie de récupération écrite en arrière-plan est rendu à
    /// l'interface, une seule fois.
    #[test]
    fn echec_de_recuperation_rendu() {
        let chemin = dossier().join("absent").join("projet.bem");
        recuperer_plus_tard(&Projet::nouveau("essai"), &chemin).unwrap();
        let debut = web_time::Instant::now();
        let e = loop {
            if let Some(e) = erreur_recuperation() { break e; }
            assert!(debut.elapsed().as_secs() < 10, "aucune erreur rendue");
            std::thread::sleep(std::time::Duration::from_millis(20));
        };
        assert!(e.contains("Copie de récupération non écrite") && e.contains("projet.recuperation.bem"), "{e}");
        assert_eq!(erreur_recuperation(), None);
    }
    static TEST: AtomicU64 = AtomicU64::new(0);
    fn dossier() -> PathBuf {
        let p = std::env::temp_dir().join(format!("ifc-v0-save-{}-{}",std::process::id(),TEST.fetch_add(1,Ordering::Relaxed)));
        std::fs::create_dir(&p).unwrap(); p
    }
    #[test]
    fn sauvegarde_rvt_source_modifiee_ou_destination_invalide() {
        let p = dossier();
        let entree = p.join("source.rvt");
        std::fs::write(&entree,b"source initiale").unwrap();
        let source = SourceRvt::ouvrir(&entree).unwrap();
        assert!(enregistrer_rvt(&source,&entree,&|_|{}).is_err());
        std::fs::write(&entree,b"source modifiee sur disque").unwrap();
        let sortie = p.join("projet.bem");
        std::fs::write(&sortie,b"ancienne sauvegarde").unwrap();
        assert!(enregistrer_rvt(&source,&sortie,&|_|{}).unwrap_err().contains("changé"));
        assert_eq!(std::fs::read(&sortie).unwrap(),b"ancienne sauvegarde");
        std::fs::remove_file(sortie).unwrap(); std::fs::remove_file(entree).unwrap(); std::fs::remove_dir(p).unwrap();
    }
    #[test]
    fn sauvegarde_rvt_v0_aller_retour_et_remplacement() {
        let base = std::env::var_os("RVT_ESSAIS").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(r"C:\Users\theba\Projets code\Decodage RVT"));
        let entree = base.join(r"essais\2026\E04_mur.rvt");
        if !entree.exists() { eprintln!("fichier d'essai absent : {}",entree.display()); return; }
        let source = SourceRvt::ouvrir(&entree).unwrap();
        let p = dossier();
        let sortie = p.join("projet.bem");
        std::fs::write(&sortie,b"ancienne sauvegarde").unwrap();
        let bilan = enregistrer_rvt(&source,&sortie,&|_|{}).unwrap();
        assert_eq!(bilan.murs,1);
        let relu = Projet::lire_json(&std::fs::read_to_string(&sortie).unwrap()).unwrap();
        assert_eq!(relu.version,modele::VERSION); assert_eq!(relu.murs.len(),1);
        assert_eq!(relu.sources[0].format,"RVT");
        let rapport = bilan.rapport.unwrap(); assert!(std::fs::read_to_string(&rapport).unwrap().contains("Conversion"));
        source.verifier().unwrap();
        std::fs::remove_file(sortie).unwrap(); std::fs::remove_file(rapport).unwrap(); std::fs::remove_dir(p).unwrap();
    }
}
