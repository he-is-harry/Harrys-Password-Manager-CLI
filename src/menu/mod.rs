use std::process;
use inquire::{Confirm, InquireError, Select, Text};
use zeroize::Zeroizing;

mod styles;
mod interactive;

use crate::constants::{ACTION_OPTIONS, Action, GENERATE_PASSWORD_ACTION_OPTIONS, GeneratePasswordAction, KEYGEN_SUCCESS_MESSAGE};
use crate::errors::{KeygenError, PasswordRetrivalError, define_unwrap_function};
use crate::keyring::{decaps_key_exists, delete_decaps_key, delete_encaps_key, encaps_key_exists, get_decaps_key, get_encaps_key, keygen};
use crate::menu::interactive::{display_password_interactive, display_password_options};
use crate::storage::passman::{decrypt_password, get_all_password_names};
use crate::storage::{passman::save_password, system::{delete_data, initialize_if_needed}};
use styles::{set_inquire_theme, prompt_password};

fn handle_inquire_error<T>(result: Result<T, InquireError>) -> T {
    match result {
        Ok(val) => val,
        Err(InquireError::OperationCanceled | InquireError::OperationInterrupted) => {
            process::exit(0);
        }
        Err(other_error) => {
            eprintln!("Program terminated due to an input error: {}", other_error);
            process::exit(1);
        }
    }
}

define_unwrap_function!(
    unwrap_keygen_error,
    KeygenError,
    "An error occurred when generating the keys"
);

define_unwrap_function!(
    unwrap_io_error,
    std::io::Error,
    "An error occured when interacting with the terminal input / output"
);

fn print_error_and_exit(message: &str) -> ! {
    eprintln!("{}", message);
    std::process::exit(1);
}

fn get_user_confirmation(prompt: &str) -> bool {
    match Confirm::new(prompt)
        .with_default(false) // Default is "No" if user hits Enter
        .prompt() 
    {
        Ok(answer) => answer,
        Err(_) => {
            eprintln!("⚠ Failed to read input. Assuming 'No'.");
            false
        }
    }
}

pub(crate) fn run_keygen() {
    let keygen_result = keygen(None);

    if let Err(keygen_error) = keygen_result {
        match keygen_error {
            KeygenError::KeyringExistsError(exists_error) => {
                eprintln!("⚠️ Key generation failed: {exists_error}");

                let confirm = get_user_confirmation(
                    "Existing keys detected. Overwriting will make stored passwords UNRECOVERABLE. Overwrite?"
                );

                if !confirm {
                    println!("Aborting. Keys remain untouched.");
                    std::process::exit(0);
                }

                println!("🔄 Overwriting keys...");
                let override_keygen_result = keygen(Some(true));
                if let Err(override_keygen_error) = override_keygen_result {
                    print_error_and_exit(&format!("❌ Failed to overwrite keys: {}", override_keygen_error));
                }
            }
            KeygenError::OsRngError(os_rng_error) => {
                print_error_and_exit(&format!("An error occurred generating random numbers from the OS: {}", os_rng_error));
            }
        }
    }

    println!("{}", KEYGEN_SUCCESS_MESSAGE);
}

pub(crate) fn delete_all_data() {
    if encaps_key_exists() {
        delete_encaps_key();
        println!("✅ Successfully deleted encryption key.");
    } else {
        println!("⏩ Encryption key does not exist. Skipping deletion.");
    }
    if decaps_key_exists() {
        delete_decaps_key();
        println!("✅ Successfully deleted decryption key.");
    } else {
        println!("⏩ Decryption key does not exist. Skipping deletion.");
    }
    delete_data();
    println!("✅ Successfully deleted password manager data.");
}

pub(crate) fn run_save_password() {
    let mut encaps_key_result = get_encaps_key();
    if encaps_key_result.is_err() && decaps_key_exists() {
        print_error_and_exit("❌ Encryption key exists but decryption key does not. Use keygen to overwrite both keys.");
    }

    let name = handle_inquire_error(Text::new("Enter a name for this password:").prompt());
    let password = Zeroizing::new(prompt_password("Enter a password to save: "));
    let master_password = Zeroizing::new(prompt_password("Enter master password: "));
    
    if encaps_key_result.is_err() { // No encaps or decaps key exists
        println!("⏩ Encryption and decryption keys do not exist. Automatically creating...");
        unwrap_keygen_error(keygen(None));
        println!("{}", KEYGEN_SUCCESS_MESSAGE);
        encaps_key_result = get_encaps_key();
    }

    let encaps_key = encaps_key_result.unwrap();

    initialize_if_needed();
    save_password(&name, &master_password, &encaps_key, &password);
    println!("✅ Successfully saved {} password.", name);
}

pub(crate) fn run_decrypt_password() {
    let decaps_key_result = get_decaps_key();
    if decaps_key_result.is_err() {
        print_error_and_exit("❌ Decryption key does not exist. Run keygen to get a decryption key.");
    }

    let password_names_result = get_all_password_names();
    if let Err(ref error) = password_names_result {
        match error {
            rusqlite::Error::QueryReturnedMoreThanOneRow => {
                eprintln!("⚠️ No passwords stored");
                std::process::exit(0);
            }
            _ => {
                print_error_and_exit(&format!("❌ An error occured when fetching password names: {}", error));
            }
        }
    }

    let password_names = password_names_result.unwrap();
    let password_name = handle_inquire_error(Select::new("Select a password to decrypt:", password_names).prompt());

    let master_password_prompt = format!("Enter master password for {}: ", password_name);
    let master_password = Zeroizing::new(prompt_password(&master_password_prompt));
    let password_result = decrypt_password(&password_name, &master_password, &decaps_key_result.unwrap());

    if let Err(ref error) = password_result {
        match error {
            PasswordRetrivalError::DecryptError => {
                print_error_and_exit("❌ Password decryption failed");
            }
            PasswordRetrivalError::QueryReturnedNoRows => {
                print_error_and_exit(&format!("❌ Password with name \"{}\" was not found", password_name));
            }
            PasswordRetrivalError::FromUtf8Error => {
                print_error_and_exit("❌ Password could not be converted to UTF8");
            }
        }
    }

    display_password_interactive(&password_result.unwrap());
}

pub(crate) fn run_generate_password() {
    let name = handle_inquire_error(Text::new("Enter a name for this password:").prompt());

    let password_generator_options = display_password_options();
    let password_result = harrys_password_manager_core::generate_password(Some(password_generator_options));
    if let Err(ref error) = password_result {
        print_error_and_exit(&format!("❌ Password generation error: {}", error));
    }

    let master_password = Zeroizing::new(prompt_password("Enter master password: "));

    let action = handle_inquire_error(Select::new("Select an action:", GENERATE_PASSWORD_ACTION_OPTIONS.to_vec()).prompt());

    let password = password_result.unwrap();

    if action == GeneratePasswordAction::SaveAndView || action == GeneratePasswordAction::Save {
        let mut encaps_key_result = get_encaps_key();
        if encaps_key_result.is_err() && decaps_key_exists() {
            print_error_and_exit("❌ Encryption key exists but decryption key does not. Use keygen to overwrite both keys.");
        }

        if encaps_key_result.is_err() { // No encaps or decaps key exists
            println!("⏩ Encryption and decryption keys do not exist. Automatically creating...");
            unwrap_keygen_error(keygen(None));
            println!("{}", KEYGEN_SUCCESS_MESSAGE);
            encaps_key_result = get_encaps_key();
        }

        let encaps_key = encaps_key_result.unwrap();

        initialize_if_needed();
        save_password(&name, &master_password, &encaps_key, &password);
        println!("✅ Successfully saved {} password.", name);
    }
    
    if action == GeneratePasswordAction::SaveAndView || action == GeneratePasswordAction::View {
        display_password_interactive(&password);
    }
}

pub(crate) fn run() {
    set_inquire_theme();
    let action = handle_inquire_error(Select::new("Select an action:", ACTION_OPTIONS.to_vec()).prompt());

    if action == Action::Keygen {
        run_keygen();
    } else if action == Action::SavePassword {
        run_save_password();
    } else if action == Action::DecryptPassword {
        run_decrypt_password();
    } else if action == Action::GeneratePassword {
        run_generate_password();
    }
}
