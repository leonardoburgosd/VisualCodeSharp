//! Datos del diálogo «Acerca de Visual Code Sharp» (spec 070).

/// Nombre visible de la aplicación.
pub const APP_NAME: &str = "Visual Code Sharp";
/// Descripción breve de la aplicación.
pub const APP_TAGLINE: &str = "IDE ligero para C# y .NET (Rust + egui + Roslyn)";
/// Repositorio de GitHub donde se implementa la aplicación.
pub const REPOSITORY_URL: &str = "https://github.com/leonardoburgosd/VisualCodeSharp";
/// Autor del proyecto.
pub const AUTHOR_NAME: &str = "Leonardo Burgos Diaz";
/// Sitio personal del autor.
pub const AUTHOR_URL: &str = "https://www.leonardoburgos.site";

/// Entrada de la lista de otros proyectos Open Source del autor.
pub struct OpenSourceProject {
    pub name: &'static str,
    pub description: &'static str,
    pub url: &'static str,
}

/// Catálogo de otros proyectos Open Source que se muestran en el diálogo.
pub const PROJECTS: &[OpenSourceProject] = &[
    OpenSourceProject {
        name: "aliceQL",
        description: "Data Weaver · Database Studio (Tauri 2 + React + Rust)",
        url: "https://github.com/leonardoburgosd/aliceql",
    },
    OpenSourceProject {
        name: "Auth0rize",
        description: "Proveedor de identidades y SSO Open Source",
        url: "https://github.com/leonardoburgosd/auth0rize.api",
    },
    OpenSourceProject {
        name: "Antara",
        description: "Plataforma de música",
        url: "https://github.com/leonardoburgosd/antara",
    },
    OpenSourceProject {
        name: "Akamika",
        description: "Plataforma de educación",
        url: "https://github.com/leonardoburgosd/akamika",
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn about_links_match_author_and_repository() {
        assert_eq!(
            REPOSITORY_URL,
            crate::updater::REPO_URL.trim_end_matches(".git")
        );
        assert_eq!(AUTHOR_NAME, "Leonardo Burgos Diaz");
        assert_eq!(AUTHOR_URL, "https://www.leonardoburgos.site");
        assert!(REPOSITORY_URL.starts_with("https://"));
        assert!(AUTHOR_URL.starts_with("https://"));
        let alice = PROJECTS
            .iter()
            .find(|project| project.name.eq_ignore_ascii_case("aliceql"))
            .expect("aliceQL debe estar en la lista de proyectos");
        assert_eq!(alice.url, "https://github.com/leonardoburgosd/aliceql");
        for project in PROJECTS {
            assert!(!project.name.is_empty());
            assert!(!project.description.is_empty());
            assert!(
                project.url.starts_with("https://"),
                "la URL de {} debe ser https",
                project.name
            );
        }
    }
}
