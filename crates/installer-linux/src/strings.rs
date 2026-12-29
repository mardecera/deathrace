use crate::install::Error;

// A key cannot be added without providing both translations.
macro_rules! catalog {
    ($($key:ident: ($es:literal, $en:literal),)*) => {
        pub struct Text { $(pub $key: &'static str,)* }
        pub const ES: Text = Text { $($key: $es,)* };
        pub const EN: Text = Text { $($key: $en,)* };

        #[test]
        fn translations_are_complete() {
            $(assert!(!ES.$key.is_empty() && !EN.$key.is_empty());)*
        }
    };
}

catalog! {
    title: ("Instalador de Deathrace", "Deathrace Setup"),
    description: ("Juego de carreras arcade", "Arcade racing game"),
    scope: ("Solo para tu usuario", "For your account only"),
    destination: ("Carpeta del juego", "Game folder"),
    intro: ("Se añadirá Deathrace al menú de aplicaciones.", "Deathrace will be added to your applications menu."),
    installed: ("Deathrace ya está instalado.", "Deathrace is already installed."),
    keep: ("Se conservarán tus ajustes y puntuaciones.", "Your settings and scores will be kept."),
    install: ("Instalar", "Install"),
    update: ("Actualizar", "Update"),
    remove: ("Desinstalar", "Uninstall"),
    confirm: ("¿Quieres quitar el juego y su acceso directo?", "Remove the game and its shortcut?"),
    cancel: ("Cancelar", "Cancel"),
    close: ("Cerrar", "Close"),
    done: ("Listo. Abre Deathrace desde el menú de aplicaciones.", "All set. Open Deathrace from the applications menu."),
    removed: ("Se ha desinstalado Deathrace.", "Deathrace has been uninstalled."),
    missing: ("Esta compilación no incluye el juego.", "This build does not include the game."),
    path: ("La ruta de datos del usuario no es válida.", "Invalid user data path."),
    conflict: ("No se modificará un archivo ajeno, alterado o enlazado:", "Cannot modify an unrelated, changed or linked file:"),
    io: ("No se pudo completar la operación. Comprueba el espacio y los permisos.", "Could not finish. Check disk space and permissions."),
}

impl Text {
    pub fn error(&self, error: &Error) -> String {
        match error {
            Error::Path => self.path.into(),
            Error::Conflict(path) => format!("{}\n{}", self.conflict, path.display()),
            Error::Io(error) => format!("{}\n{error}", self.io),
        }
    }
}

#[test]
fn errors_use_selected_language() {
    assert_eq!(ES.error(&Error::Path), ES.path);
    assert_ne!(ES.error(&Error::Path), EN.error(&Error::Path));
}
