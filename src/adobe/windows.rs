//! Automation : chaque logiciel Adobe s'annonce à Windows sous un nom fixe, qui
//! suffit pour l'ouvrir et l'appeler.

use super::{App, Refusal};
use anyhow::{Context as _, anyhow};
use std::{
    mem::ManuallyDrop,
    thread,
    time::{Duration, Instant},
};
use windows::{
    Win32::{
        Foundation::{RPC_E_CALL_REJECTED, RPC_E_SERVERCALL_RETRYLATER},
        System::{
            Com::{
                CLSCTX_LOCAL_SERVER, CLSIDFromProgID, COINIT_MULTITHREADED, CoCreateInstance,
                CoInitializeEx, CoUninitialize, DISPATCH_METHOD, DISPPARAMS, EXCEPINFO, IDispatch,
            },
            Variant::{VARIANT, VT_BSTR},
        },
        UI::WindowsAndMessaging::{
            FindWindowW, IsIconic, SW_RESTORE, SetForegroundWindow, ShowWindow,
        },
    },
    core::{Error, GUID, PCWSTR, w},
};

/// Un logiciel qui démarre, ou qui affiche un message, refuse les appels.
const PATIENCE: Duration = Duration::from_secs(120);
/// `LOCALE_USER_DEFAULT`
const LOCALE: u32 = 0x400;

fn registered_name(app: App) -> PCWSTR {
    match app {
        App::Illustrator => w!("Illustrator.Application"),
        App::Photoshop => w!("Photoshop.Application"),
    }
}

/// La classe de sa fenêtre principale.
fn window_class(app: App) -> PCWSTR {
    match app {
        App::Illustrator => w!("illustrator"),
        App::Photoshop => w!("Photoshop"),
    }
}

pub fn is_installed(app: App) -> bool {
    // SAFETY: le nom est une chaîne constante terminée par un zéro.
    unsafe { CLSIDFromProgID(registered_name(app)) }.is_ok()
}

pub fn run(app: App, script: &str) -> Result<String, Refusal> {
    // COM se règle fil par fil : celui-ci n'est qu'à nous.
    let answer = thread::scope(|scope| {
        scope
            .spawn(|| {
                // SAFETY: défait plus bas, une fois l'objet rendu.
                unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }.ok()?;
                let answer = ask(app, script);
                unsafe { CoUninitialize() };
                answer
            })
            .join()
    });
    let answer = answer.ok().context("l'appel s'est interrompu")??;
    bring_to_front(app);
    Ok(answer)
}

fn ask(app: App, script: &str) -> anyhow::Result<String> {
    // SAFETY: COM est initialisé sur ce fil. L'appel rend le logiciel déjà
    // ouvert, ou l'ouvre.
    let object: IDispatch = unsafe {
        let class = CLSIDFromProgID(registered_name(app))?;
        CoCreateInstance(&class, None, CLSCTX_LOCAL_SERVER)?
    };
    patiently(|| call(&object, w!("DoJavaScript"), script))
}

fn patiently<T>(attempt: impl Fn() -> anyhow::Result<T>) -> anyhow::Result<T> {
    let start = Instant::now();
    let busy = |error: &anyhow::Error| {
        let code = error.downcast_ref().map(Error::code);
        code == Some(RPC_E_CALL_REJECTED) || code == Some(RPC_E_SERVERCALL_RETRYLATER)
    };
    loop {
        match attempt() {
            Err(error) if busy(&error) && start.elapsed() < PATIENCE => {
                thread::sleep(Duration::from_millis(500));
            }
            done => return done,
        }
    }
}

/// Appelle une méthode par son nom, avec un texte pour seul argument.
fn call(object: &IDispatch, method: PCWSTR, argument: &str) -> anyhow::Result<String> {
    let mut place = 0;
    let mut argument = VARIANT::from(argument);
    let arguments = DISPPARAMS {
        rgvarg: &mut argument,
        cArgs: 1,
        ..Default::default()
    };
    let mut answer = VARIANT::default();
    let mut problem = EXCEPINFO::default();
    // SAFETY: tous les pointeurs désignent des variables d'ici, vivantes
    // jusqu'au retour des deux appels.
    let called = unsafe {
        object.GetIDsOfNames(&GUID::zeroed(), &method, 1, LOCALE, &mut place)?;
        object.Invoke(
            place,
            &GUID::zeroed(),
            LOCALE,
            DISPATCH_METHOD,
            &arguments,
            Some(&mut answer),
            Some(&mut problem),
            None,
        )
    };
    // Ces textes sont à nous : à rendre une fois lus.
    let [_, reason, _] = [
        problem.bstrSource,
        problem.bstrDescription,
        problem.bstrHelpFile,
    ]
    .map(ManuallyDrop::into_inner);
    called.map_err(|error| match reason.is_empty() {
        true => error.into(),
        false => anyhow!("{reason}"),
    })?;
    Ok(text(&answer))
}

/// Vide si la réponse est autre chose.
fn text(answer: &VARIANT) -> String {
    if answer.vt() != VT_BSTR {
        return String::new();
    }
    // SAFETY: `vt` annonce que c'est ce champ qui est rempli.
    unsafe { answer.Anonymous.Anonymous.Anonymous.bstrVal.to_string() }
}

/// Windows le permet à l'application que l'utilisateur vient de cliquer. S'il
/// est passé à autre chose entre-temps, rien ne le dérange.
fn bring_to_front(app: App) {
    // SAFETY: une fenêtre disparue entre-temps fait seulement échouer ces appels.
    unsafe {
        if let Ok(window) = FindWindowW(window_class(app), None) {
            if IsIconic(window).as_bool() {
                _ = ShowWindow(window, SW_RESTORE);
            }
            _ = SetForegroundWindow(window);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::System::Com::CLSCTX_INPROC_SERVER;

    /// Un objet que tous les Windows possèdent, appelé de la même façon.
    #[test]
    fn methods_are_called_by_name() {
        // SAFETY: comme dans `run`.
        unsafe {
            CoInitializeEx(None, COINIT_MULTITHREADED).ok().unwrap();
            {
                let class = CLSIDFromProgID(w!("WScript.Shell")).unwrap();
                let shell: IDispatch =
                    CoCreateInstance(&class, None, CLSCTX_INPROC_SERVER).unwrap();
                let text = call(&shell, w!("ExpandEnvironmentStrings"), "é %OS%").unwrap();
                assert_eq!(text, "é Windows_NT");
                assert!(call(&shell, w!("Absent"), "").is_err());
                let unknown = call(&shell, w!("RegRead"), r"HKCU\ColorSteps\Absent");
                assert!(unknown.unwrap_err().to_string().contains("Absent"));
            }
            CoUninitialize();
        }
    }
}
