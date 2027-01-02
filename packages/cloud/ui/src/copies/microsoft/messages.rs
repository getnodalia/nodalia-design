// SPDX-License-Identifier: MIT
use nodalia_microsoft::Error;
#[derive(Clone, Copy)]
pub(super) struct Text(pub(super) bool);
impl Text {
    pub fn get(self, es: &'static str, en: &'static str) -> &'static str {
        if self.0 {
            es
        } else {
            en
        }
    }
    pub fn error(self, e: Error) -> &'static str {
        match e{
            Error::Config=>self.get("Revisa el registro de Nodalia en Microsoft Entra.","Check the Nodalia registration in Microsoft Entra."),
            Error::Link=>self.get("Pega un enlace HTTPS de OneDrive o SharePoint.","Paste a OneDrive or SharePoint HTTPS link."),
            Error::Cancelled=>self.get("Acceso cancelado o caducado.","Sign-in cancelled or timed out."),
            Error::Callback=>self.get("No se pudo completar el acceso local.","Could not complete local sign-in."),
            Error::Expired=>self.get("Sesión caducada. Conserva tus cambios y vuelve a entrar.","Session expired. Keep your changes and sign in again."),
            Error::AdminConsent=>self.get("Tu organización exige que un administrador autorice Nodalia Office. Puedes elegir otra cuenta que ya tenga acceso al archivo.","Your organization requires administrator approval for Nodalia Office. You can choose another account that already has access to the file."),
            Error::ConsentDenied=>self.get("Microsoft no concedió acceso. Si apareció un aviso de aprobación, solo un administrador de esa organización puede autorizar la aplicación.","Microsoft did not grant access. If an approval notice appeared, only an administrator in that organization can authorize the app."),
            Error::Permission=>self.get("Revisa la cuenta y los permisos del enlace o consulta con tu organización.","Check the account and link permissions or contact your organization."),
            Error::Missing=>self.get("El archivo o enlace ha dejado de estar disponible.","The file or link is no longer available."),
            Error::Offline=>self.get("No se pudo conectar con Microsoft. Comprueba la red.","Cannot reach Microsoft. Check your connection."),
            Error::Invalid=>self.get("No se ha podido validar la respuesta de Microsoft.","Could not verify the Microsoft response."),
            Error::TooLarge=>self.get("El archivo supera el límite de 64 MiB.","File exceeds the 64 MiB limit."),
            Error::WrongType=>self.get("Selecciona un documento compatible con esta aplicación.","Choose a document supported by this application."),
            Error::Changed=>self.get("Ha cambiado el original. Conserva tu edición y vuelve a consultar los datos.","The original changed. Keep your edit and reload the data."),
            Error::Locked=>self.get("Office ha bloqueado el archivo. Espera a que se libere.","Office has locked the file. Wait for the lock to be released."),
            Error::Busy(_)=>self.get("Microsoft ha limitado temporalmente las solicitudes.","Microsoft temporarily limited requests."),
            Error::Unsupported=>self.get("Esta cuenta u hoja no admite la operación. Puedes abrir una copia.","This account or sheet does not support this action. You can open a copy."),
            Error::Address=>self.get("Indica una celda válida, por ejemplo C12.","Enter a valid cell, such as C12."),
            Error::Value=>self.get("Revisa el valor. No se admiten fórmulas, vaciados ni cambios de tipo.","Check the value. Formulas, clearing cells and type changes are not supported."),
            Error::Unconfirmed=>self.get("No se ha podido confirmar el cambio. Copia el valor y comprueba la hoja antes de volver a publicarlo.","Change not confirmed. Copy the value and check the sheet before publishing again."),
        }
    }
}
