pub(crate) static SERVICE_NAME: &str = "Harry's Password Manager";
pub(crate) static ENCAPS_KEY_NAME: &str = "encaps-key";
pub(crate) static DECAPS_KEY_NAME: &str = "decaps-key";
pub(crate) static STORAGE_QUALIFIER: &str = "";
pub(crate) static STORAGE_ORGANIZATION: &str = "";
pub(crate) static STORAGE_APPLICATION: &str = "Harrys-Password-Manager";
pub(crate) static STORAGE_DB_FILE_NAME: &str = "harrys-password-manager.db";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    GeneratePassword,
    SavePassword,
    DecryptPassword,
    Keygen,
}

impl std::fmt::Display for Action {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Action::GeneratePassword => write!(f, "Generate Password"),
            Action::SavePassword => write!(f, "Save Password"),
            Action::DecryptPassword => write!(f, "Decrypt Password"),
            Action::Keygen => write!(f, "Keygen"),
        }
    }
}

pub(crate) static ACTION_OPTIONS: [Action; 4] = [
    Action::GeneratePassword,
    Action::SavePassword,
    Action::DecryptPassword,
    Action::Keygen,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GeneratePasswordAction {
    SaveAndView,
    View,
    Save,
}

impl std::fmt::Display for GeneratePasswordAction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            GeneratePasswordAction::SaveAndView => write!(f, "Save and View"),
            GeneratePasswordAction::View => write!(f, "View"),
            GeneratePasswordAction::Save => write!(f, "Save"),
        }
    }
}

pub(crate) static GENERATE_PASSWORD_ACTION_OPTIONS: [GeneratePasswordAction; 3] = [
    GeneratePasswordAction::SaveAndView,
    GeneratePasswordAction::View,
    GeneratePasswordAction::Save,
];

pub(crate) static KEYGEN_SUCCESS_MESSAGE: &str = "✅ Successfully generated and encryption and decryption keys to OS secure store.";
