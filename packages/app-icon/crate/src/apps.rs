// SPDX-License-Identifier: MIT
//! One constant per app. They are constants, not statics, so an app only carries its own three
//! drawings.

use crate::AppIcon;

macro_rules! app {
    ($name:ident, $id:literal, $entry:literal) => {
        pub const $name: AppIcon = AppIcon {
            id: $id,
            app_id: concat!("dev.danielmiguelt.", $entry),
            work: include_bytes!(concat!("../icons/", $id, "-work.png")),
            face: include_bytes!(concat!("../icons/", $id, "-face.png")),
            piece: include_bytes!(concat!("../icons/", $id, "-piece.png")),
        };
    };
}

app!(ABACO, "abaco", "Abaco");
app!(AGORA, "agora", "Agora");
app!(ANIMA, "anima", "Anima");
app!(ATLAS, "atlas", "Atlas");
app!(BRUJULA, "brujula", "Brujula");
app!(BUZON, "buzon", "Buzon");
app!(CELDAS, "celdas", "Celdas");
app!(CIRCUITO, "circuito", "Circuito");
app!(CODIGO, "codigo", "Codigo");
app!(FORJA, "forja", "Forja");
app!(HITO, "hito", "Hito");
app!(LAMINA, "lamina", "Lamina");
app!(LETRA, "letra", "Letra");
app!(LIENZO, "lienzo", "Lienzo");
app!(LUMBRE, "lumbre", "Lumbre");
app!(LUZ, "luz", "Luz");
app!(ONDA, "onda", "Onda");
app!(ORBE, "orbe", "Orbe");
app!(PAPEL, "papel", "Papel");
app!(PLIEGO, "pliego", "Pliego");
app!(PLUMA, "pluma", "Pluma");
app!(PULSO, "pulso", "Pulso");
app!(RELIEVE, "relieve", "Relieve");
app!(TOMA, "toma", "Toma");
app!(TORNO, "torno", "Torno");
app!(TRAMA, "trama", "Trama");
app!(VINILO, "vinilo", "Vinilo");
app!(VORTIA, "vortia", "Vortia");

#[cfg(test)]
pub(crate) const ALL: &[AppIcon] = &[
    ABACO, AGORA, ANIMA, ATLAS, BRUJULA, BUZON, CELDAS, CIRCUITO, CODIGO, FORJA, HITO, LAMINA,
    LETRA, LIENZO, LUMBRE, LUZ, ONDA, ORBE, PAPEL, PLIEGO, PLUMA, PULSO, RELIEVE, TOMA, TORNO,
    TRAMA, VINILO, VORTIA,
];
