//! Verificarea manuală a versiunii noi. Pornește DOAR la cererea utilizatorului (`cuantor update` sau
//! meniul Ajutor), niciodată singură. Doar citire: nu descarcă și nu instalează nimic.
//! Singurul server contactat este `api.github.com`, care vede adresa IP a utilizatorului.
//!
//! Textele sunt în ordinea limbilor din interfață și din CLI: RO EN FR DE ES IT PT HU.

use serde_json::Value;
use std::cmp::Ordering;
use std::time::Duration;

pub const HOST: &str = "api.github.com";
pub const RELEASES_PAGE: &str = "https://github.com/chiuta/CUANTOR/releases";
const RELEASES_API: &str = "https://api.github.com/repos/chiuta/CUANTOR/releases?per_page=20";
const TAGS_API: &str = "https://api.github.com/repos/chiuta/CUANTOR/tags?per_page=30";

/// Rezultatul verificării.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// Versiunea instalată este cel puțin la fel de nouă ca cea mai nouă publicată.
    Latest,
    /// Există o versiune mai nouă (fără `v` în față).
    Newer(String),
}

/// De ce nu s-a putut verifica.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Failure {
    /// Fără rețea, DNS, TLS, timp expirat.
    Unreachable(String),
    /// Serverul a răspuns cu un cod HTTP de eroare.
    Status(u16),
    /// Răspuns care nu poate fi citit.
    BadResponse,
    /// Nu există nicio versiune publicată.
    NoVersion,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
enum Ident {
    Num(u64),
    Text(String),
}

/// Versiune în stil SemVer: `1.2.3` sau `1.2.3-alpha.10`; `alpha.10` este mai nouă decât `alpha.9`.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Version {
    core: [u64; 4],
    pre: Vec<Ident>,
}

impl Version {
    /// Acceptă `v?<cifră>…`; orice altceva (de exemplu `engine-v1.0`) nu este o versiune.
    fn parse(tag: &str) -> Option<Version> {
        let s = tag.trim();
        let s = s.strip_prefix(['v', 'V']).unwrap_or(s);
        if !s.starts_with(|c: char| c.is_ascii_digit()) {
            return None;
        }
        let s = s.split('+').next().unwrap_or(s);
        let (nums, pre) = s.split_once('-').map_or((s, None), |(a, b)| (a, Some(b)));
        let mut core = [0u64; 4];
        for (i, p) in nums.split('.').enumerate() {
            *core.get_mut(i)? = p.parse().ok()?;
        }
        let pre = match pre {
            None => Vec::new(),
            Some(p) => p
                .split('.')
                .map(|i| match i.parse::<u64>() {
                    Ok(n) => Some(Ident::Num(n)),
                    Err(_)
                        if !i.is_empty()
                            && i.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') =>
                    {
                        Some(Ident::Text(i.into()))
                    }
                    Err(_) => None,
                })
                .collect::<Option<Vec<_>>>()?,
        };
        Some(Version { core, pre })
    }
}

impl Ord for Version {
    fn cmp(&self, other: &Self) -> Ordering {
        self.core
            .cmp(&other.core)
            .then_with(|| match (self.pre.is_empty(), other.pre.is_empty()) {
                (true, true) => Ordering::Equal,
                (true, false) => Ordering::Greater,
                (false, true) => Ordering::Less,
                (false, false) => self.pre.cmp(&other.pre),
            })
    }
}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Cea mai nouă versiune dintr-o listă JSON: `field` este numele câmpului cu eticheta.
/// Ciornele se sar; pre-lansările se iau în seamă.
fn newest(json: &str, field: &str) -> Result<Option<(Version, String)>, Failure> {
    let list: Vec<Value> = serde_json::from_str(json).map_err(|_| Failure::BadResponse)?;
    let mut best: Option<(Version, String)> = None;
    for item in &list {
        let tag = item[field].as_str().ok_or(Failure::BadResponse)?;
        if item["draft"].as_bool() == Some(true) {
            continue;
        }
        let Some(v) = Version::parse(tag) else {
            continue;
        };
        if best.as_ref().is_none_or(|(b, _)| v > *b) {
            best = Some((v, tag.trim_start_matches(['v', 'V']).to_string()));
        }
    }
    Ok(best)
}

/// Logica verificării, cu descărcarea dată din afară (testele nu folosesc rețeaua).
fn check_with(
    current: &str,
    get: &dyn Fn(&str) -> Result<String, Failure>,
) -> Result<Outcome, Failure> {
    let mine = Version::parse(current).ok_or(Failure::BadResponse)?;
    let mut found = newest(&get(RELEASES_API)?, "tag_name")?;
    if found.is_none() {
        found = newest(&get(TAGS_API)?, "name")?;
    }
    match found {
        None => Err(Failure::NoVersion),
        Some((v, name)) if v > mine => Ok(Outcome::Newer(name)),
        Some(_) => Ok(Outcome::Latest),
    }
}

fn http_get(url: &str) -> Result<String, Failure> {
    let agent = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(15))
        .build();
    let request = agent
        .get(url)
        .set("User-Agent", "CUANTOR-update-check")
        .set("Accept", "application/vnd.github+json");
    match request.call() {
        Ok(resp) => resp.into_string().map_err(|_| Failure::BadResponse),
        Err(ureq::Error::Status(code, _)) => Err(Failure::Status(code)),
        Err(e) => Err(Failure::Unreachable(e.to_string())),
    }
}

/// Caută o versiune mai nouă decât `current`. Se cheamă numai la cererea utilizatorului.
pub fn check(current: &str) -> Result<Outcome, Failure> {
    check_with(current, &http_get)
}

const NOTICE: [&str; 8] = [
    "Se contactează {h}, care vede adresa ta IP. Nu se descarcă și nu se instalează nimic.",
    "Contacting {h}, which sees your IP address. Nothing is downloaded or installed.",
    "Connexion à {h}, qui voit votre adresse IP. Rien n'est téléchargé ni installé.",
    "{h} wird kontaktiert und sieht Ihre IP-Adresse. Es wird nichts heruntergeladen oder installiert.",
    "Se contacta con {h}, que ve tu dirección IP. No se descarga ni se instala nada.",
    "Contatto con {h}, che vede il tuo indirizzo IP. Non viene scaricato né installato nulla.",
    "A contactar {h}, que vê o seu endereço IP. Nada é transferido nem instalado.",
    "Kapcsolódás ide: {h}; a kiszolgáló látja az IP-címét. Semmit nem tölt le és nem telepít.",
];
const LATEST: [&str; 8] = [
    "Ai cea mai nouă versiune ({x}).",
    "You have the latest version ({x}).",
    "Vous avez la dernière version ({x}).",
    "Sie haben die neueste Version ({x}).",
    "Tienes la versión más reciente ({x}).",
    "Hai l'ultima versione ({x}).",
    "Tem a versão mais recente ({x}).",
    "A legújabb verziót használja ({x}).",
];
const NEWER: [&str; 8] = [
    "Există versiunea {x}:",
    "Version {x} is available:",
    "La version {x} est disponible :",
    "Version {x} ist verfügbar:",
    "La versión {x} está disponible:",
    "È disponibile la versione {x}:",
    "A versão {x} está disponível:",
    "Elérhető a(z) {x} verzió:",
];
const UNREACHABLE: [&str; 8] = [
    "Nu am putut contacta {h} (fără internet?): {x}",
    "Could not reach {h} (no internet connection?): {x}",
    "Impossible de contacter {h} (pas de connexion internet ?) : {x}",
    "{h} ist nicht erreichbar (keine Internetverbindung?): {x}",
    "No se pudo contactar con {h} (¿sin conexión a internet?): {x}",
    "Impossibile contattare {h} (manca la connessione?): {x}",
    "Não foi possível contactar {h} (sem ligação à internet?): {x}",
    "Nem sikerült elérni: {h} (nincs internetkapcsolat?): {x}",
];
const STATUS: [&str; 8] = [
    "{h} a răspuns cu eroarea HTTP {x}.",
    "{h} answered with HTTP error {x}.",
    "{h} a répondu avec l'erreur HTTP {x}.",
    "{h} antwortete mit dem HTTP-Fehler {x}.",
    "{h} respondió con el error HTTP {x}.",
    "{h} ha risposto con l'errore HTTP {x}.",
    "{h} respondeu com o erro HTTP {x}.",
    "{h} válasza HTTP-hiba: {x}.",
];
const BAD_RESPONSE: [&str; 8] = [
    "Răspuns neașteptat de la {h}.",
    "Unexpected response from {h}.",
    "Réponse inattendue de {h}.",
    "Unerwartete Antwort von {h}.",
    "Respuesta inesperada de {h}.",
    "Risposta inattesa da {h}.",
    "Resposta inesperada de {h}.",
    "Váratlan válasz innen: {h}.",
];
const NO_VERSION: [&str; 8] = [
    "Nu există încă nicio versiune publicată.",
    "No published version was found.",
    "Aucune version publiée n'a été trouvée.",
    "Keine veröffentlichte Version gefunden.",
    "No se ha encontrado ninguna versión publicada.",
    "Nessuna versione pubblicata trovata.",
    "Não foi encontrada nenhuma versão publicada.",
    "Nem található közzétett verzió.",
];

fn fill(templates: &[&str; 8], lang: usize, x: &str) -> String {
    templates[lang % 8].replace("{h}", HOST).replace("{x}", x)
}

/// Ce se spune înainte de a contacta serverul.
pub fn notice(lang: usize) -> String {
    fill(&NOTICE, lang, "")
}

/// Rezultatul în limba cerută (la `Newer`, legătura [`RELEASES_PAGE`] o adaugă apelantul).
pub fn describe(result: &Result<Outcome, Failure>, current: &str, lang: usize) -> String {
    match result {
        Ok(Outcome::Latest) => fill(&LATEST, lang, current),
        Ok(Outcome::Newer(v)) => fill(&NEWER, lang, v),
        Err(Failure::Unreachable(e)) => fill(&UNREACHABLE, lang, e),
        Err(Failure::Status(c)) => fill(&STATUS, lang, &c.to_string()),
        Err(Failure::BadResponse) => fill(&BAD_RESPONSE, lang, ""),
        Err(Failure::NoVersion) => fill(&NO_VERSION, lang, ""),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    fn v(s: &str) -> Version {
        Version::parse(s).unwrap_or_else(|| panic!("{s} nu este versiune"))
    }

    #[test]
    fn versions_compare_like_semver() {
        assert!(v("0.1.0-alpha.10") > v("0.1.0-alpha.9"));
        assert!(v("0.2.10") > v("0.2.9") && v("v0.3.0") > v("0.2.99"));
        assert!(v("0.3.0") > v("0.3.0-rc.1") && v("0.3.1-alpha") > v("0.3.0"));
        assert!(v("1.0.0-beta") > v("1.0.0-alpha.99") && v("1.0.0-alpha.1") > v("1.0.0-alpha"));
        assert_eq!(v("v1.2"), v("1.2.0"));
    }

    #[test]
    fn only_version_like_tags_count() {
        for bad in [
            "engine-v1.0.0",
            "nightly",
            "v",
            "",
            "1.x",
            "1.0.0-",
            "1.2.3.4.5",
        ] {
            assert!(Version::parse(bad).is_none(), "{bad}");
        }
    }

    const RELEASES: &str = r#"[
        {"tag_name":"v0.9.0","draft":true},
        {"tag_name":"engine-v9.0.0","draft":false},
        {"tag_name":"v0.2.2","draft":false,"prerelease":false},
        {"tag_name":"v0.3.0-rc.1","draft":false,"prerelease":true}
    ]"#;

    fn fake<'a>(
        releases: &'a str,
        tags: &'a str,
        seen: &'a RefCell<Vec<String>>,
    ) -> impl Fn(&str) -> Result<String, Failure> + 'a {
        move |url| {
            seen.borrow_mut().push(url.to_string());
            Ok(if url == TAGS_API { tags } else { releases }.to_string())
        }
    }

    #[test]
    fn releases_skip_drafts_and_keep_prereleases() {
        let seen = RefCell::new(Vec::new());
        let get = fake(RELEASES, "[]", &seen);
        assert_eq!(
            check_with("0.2.2", &get),
            Ok(Outcome::Newer("0.3.0-rc.1".into()))
        );
        assert_eq!(check_with("0.3.0", &get), Ok(Outcome::Latest));
        assert_eq!(*seen.borrow(), [RELEASES_API, RELEASES_API]);
    }

    #[test]
    fn falls_back_to_tags_when_there_are_no_releases() {
        let seen = RefCell::new(Vec::new());
        let tags = r#"[{"name":"v0.2.1"},{"name":"engine-v9"},{"name":"v0.2.10"}]"#;
        let get = fake(r#"[{"tag_name":"v2.0.0","draft":true}]"#, tags, &seen);
        assert_eq!(
            check_with("0.2.2", &get),
            Ok(Outcome::Newer("0.2.10".into()))
        );
        assert_eq!(*seen.borrow(), [RELEASES_API, TAGS_API]);
        assert_eq!(
            check_with("0.2.2", &fake("[]", "[]", &seen)),
            Err(Failure::NoVersion)
        );
    }

    #[test]
    fn bad_responses_and_network_failures() {
        let seen = RefCell::new(Vec::new());
        for bad in [r#"{"message":"rate limit"}"#, "<html>", r#"[{"x":1}]"#] {
            let got = check_with("0.2.2", &fake(bad, "[]", &seen));
            assert_eq!(got, Err(Failure::BadResponse), "{bad}");
        }
        let offline = |_: &str| Err(Failure::Unreachable("dns".into()));
        assert_eq!(
            check_with("0.2.2", &offline),
            Err(Failure::Unreachable("dns".into()))
        );
    }

    #[test]
    fn every_message_exists_in_every_language() {
        let results = [
            Ok(Outcome::Latest),
            Ok(Outcome::Newer("9.9.9".into())),
            Err(Failure::Unreachable("dns".into())),
            Err(Failure::Status(403)),
            Err(Failure::BadResponse),
            Err(Failure::NoVersion),
        ];
        for lang in 0..8 {
            assert!(notice(lang).contains(HOST), "{lang}");
            for r in &results {
                let s = describe(r, "0.2.2", lang);
                assert!(
                    !s.is_empty() && !s.contains("{h}") && !s.contains("{x}"),
                    "{s}"
                );
            }
            assert!(describe(&results[1], "0.2.2", lang).contains("9.9.9"));
        }
    }

    #[test]
    fn current_version_is_parsable() {
        assert!(Version::parse(env!("CARGO_PKG_VERSION")).is_some());
    }
}
