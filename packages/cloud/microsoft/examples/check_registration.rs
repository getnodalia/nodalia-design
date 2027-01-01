// SPDX-License-Identifier: MIT
//! Compare the selected public Entra fields with the desktop pilot. No network or token access.
use nodalia_microsoft::SignIn;
use serde_json::Value;
use std::io::{self, Read};
use std::process::ExitCode;

const ACCESS: &str = include_str!("../entra-permissions.json");
const LIMIT: u64 = 128 * 1024;

fn check(id: &str, registration: &Value) -> Result<(), &'static str> {
    if !registration["appId"]
        .as_str()
        .is_some_and(|s| s.eq_ignore_ascii_case(id))
    {
        return Err("El registro no coincide con NODALIA_MICROSOFT_CLIENT_ID.");
    }
    if registration["signInAudience"] != "AzureADandPersonalMicrosoftAccount" {
        return Err(
            "El piloto está configurado para cuentas educativas, profesionales y personales.",
        );
    }
    let Some(redirects) = registration["publicClient"]["redirectUris"].as_array() else {
        return Err("Falta la plataforma de aplicaciones móviles y de escritorio.");
    };
    if redirects.len() != 1
        || !matches!(
            redirects[0].as_str(),
            Some("http://localhost" | "http://localhost/")
        )
    {
        return Err("Se esperaba únicamente http://localhost en las redirecciones de escritorio.");
    }
    let access: Value =
        serde_json::from_str(ACCESS).map_err(|_| "Revisa entra-permissions.json.")?;
    if registration["requiredResourceAccess"] != access {
        return Err("El registro debe declarar solo Files.ReadWrite delegado de Microsoft Graph.");
    }
    Ok(())
}

fn inspect() -> Result<(), &'static str> {
    let id = SignIn::configured().ok_or("Falta un identificador de cliente válido.")?;
    let mut bytes = Vec::new();
    io::stdin()
        .lock()
        .take(LIMIT + 1)
        .read_to_end(&mut bytes)
        .map_err(|_| "No se pudo leer el registro.")?;
    if bytes.len() as u64 > LIMIT {
        return Err("La entrada supera el límite. Consulta solo los campos indicados en la guía.");
    }
    let obj =
        serde_json::from_slice(&bytes).map_err(|_| "Se esperaba el JSON de az ad app show.")?;
    check(&id, &obj)
}
fn main() -> ExitCode {
    match inspect() {
        Ok(()) => {
            println!("Configuración del piloto correcta. El acceso a Microsoft aún requiere una prueba con usuarios.");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const ID: &str = "01234567-89ab-cdef-0123-456789abcdef";
    fn registration() -> Value {
        json!({"appId":ID, "signInAudience":"AzureADandPersonalMicrosoftAccount", "publicClient":{"redirectUris":["http://localhost"]},
            "requiredResourceAccess":[{"resourceAppId":"00000003-0000-0000-c000-000000000000","resourceAccess":[{"id":"5c28f0bf-8a70-41f1-8ab2-9032436ddb65","type":"Scope"}]}]})
    }
    #[test]
    fn exact_config_and_normalized_redirect() {
        let mut good = registration();
        assert!(check(ID, &good).is_ok());
        good["publicClient"]["redirectUris"][0] = json!("http://localhost/");
        assert!(check(&ID.to_uppercase(), &good).is_ok());
    }
    #[test]
    fn reject_other_id_audience_or_platform() {
        assert!(check("00000000-0000-4000-8000-000000000123", &registration()).is_err());
        let mut bad = registration();
        bad["signInAudience"] = json!("AzureADMyOrg");
        assert!(check(ID, &bad).is_err());
        for platform in [
            Value::Null,
            json!({"redirectUris":["https://example.org"]}),
            json!({"redirectUris":["http://localhost","https://example.org"]}),
        ] {
            let mut bad = registration();
            bad["publicClient"] = platform;
            assert!(check(ID, &bad).is_err());
        }
    }
    #[test]
    fn reject_app_roles_and_extra_permissions() {
        let mut bad = registration();
        bad["requiredResourceAccess"][0]["resourceAccess"][0]["type"] = json!("Role");
        assert!(check(ID, &bad).is_err());
        let mut bad = registration();
        bad["requiredResourceAccess"][0]["resourceAccess"] = json!([registration()["requiredResourceAccess"][0]["resourceAccess"][0],{"type":"Scope","id":"extra"}]);
        assert!(check(ID, &bad).is_err());
    }
}
