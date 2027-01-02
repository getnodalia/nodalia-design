# Estado y pendientes

Versión: `0.1.0-alpha.1`. Este documento es la fuente de verdad sobre qué está hecho. Si algo no aparece como verificado, no lo está.

## Qué funciona y cómo se ha comprobado

| Área | Estado | Comprobación |
| --- | --- | --- |
| Tokens DTCG (190) con capas primitivo → semántico → componente | Operativo | `npm run validate`: alias, ciclos, tipos, capas |
| Modos claro, oscuro, claro alto contraste, oscuro alto contraste | Operativo | Validación WCAG de pares texto/fondo (4,5:1 y 3:1; 7:1 y 4,5:1 en alto contraste) |
| Densidades compacta / regular / cómoda | Operativo | Tests de navegador: altura de control medida |
| Movimiento reducido (sistema y forzado) | Operativo | Tests de navegador: duraciones computadas a 0 ms |
| Salida CSS | Operativo | Matriz de 12 combinaciones de cascada en Chromium |
| Componentes web (`@nodalia/web`) | Operativo en Chromium | 53 tests de navegador, 16 ejecuciones de axe-core sin violaciones, teclado |
| Catálogo y 3 demostraciones | Operativo | Tests de navegador (humo, interacción y axe) |
| Acento por app (17 apps) | Operativo en tokens, web (CSS), Rust y Qt Widgets | Cada acento pasa la validación completa de contraste en los 4 modos; tests de luminancia, tono y alcance |
| Iconos (`@nodalia/icons`, 501) | Operativo; 55 en uso en Vortia 0.5.0, los de dibujo vectorial en Pluma, todos como tema de iconos GTK en Vinilo 2.0, el resto solo revisados en hoja de contactos | 7 tests: solo formas simples, sin color propio, dentro de la rejilla, *sprite* e índice completos |
| Qt Widgets (`@nodalia/qtwidgets`) | En uso en Vortia 0.5.0 (Qt 6, Fusion, macOS, claro y oscuro) | 8 tests: cada marcador resuelve en los 4 modos y 3 densidades, sin literales en la plantilla, contraste de los pares que dibuja; revisión visual con capturas de Vortia |
| Crate Rust `nodalia-theme` (`@nodalia/egui`) | Compila y pasa sus tests con egui 0.37 | 6 tests del generador (incluye que `tokens.rs` coincide con los tokens); 12 tests Rust: contraste de los pares que dibuja egui, métricas por densidad, movimiento reducido, aplicación a un `Context` |
| Compilación reproducible | Operativo | `npm run check:repro`: dos compilaciones limpias, SHA-256 idéntico en 19 ficheros |
| Linter de CSS (sin literales de color ni de tamaño, sin variables desconocidas) | Operativo | Tests unitarios del linter y ejecución sobre el CSS real |
| Presupuesto de tamaño | Operativo | CSS y comportamientos comprobados en gzip |

Totales en la última ejecución completa: 66 tests unitarios, 14 tests Rust y 53 de navegador, todos correctos.

## Qué NO está verificado

- **Los acentos por app en una interfaz.** Están validados por contraste y vistos como rampas de color, pero ninguna app se ha mostrado todavía con su acento. GTK y Qt Quick no los tienen.
- **Qt Widgets fuera de macOS.** Solo se ha visto en Vortia sobre macOS; Linux, Windows y los modos de alto contraste están sin revisar.
- **egui en una app real.** El estilo se construye y se comprueba por valores, pero nadie ha revisado visualmente una app con él. La primera integración (Vortia en Rust) dirá qué hay que ajustar.
- **GTK4.** `@nodalia/gtk` genera las hojas de color por modo (con los colores con nombre de libadwaita para quien aún la use) y de métricas por densidad, y trae una hoja de widgets escrita a mano que solo lee variables. El crate `nodalia-gtk` (GTK ≥ 4.20, sin libadwaita) instala las hojas, sigue las preferencias del sistema y aporta los widgets adaptativos: vista de navegación, barras, panel lateral superpuesto, hoja inferior, diálogos en la ventana, puntos de ruptura, filas de preferencias, páginas de estado y avisos. Se prueba que el crate compila sin avisos de clippy, su lógica pura con tests y que las hojas que incrusta coinciden con las generadas. **El aspecto y el comportamiento en un GTK real se revisan con Vinilo 2.0**; `tools/check-gtk.py` comprueba en CI que GTK analiza cada hoja y resuelve cada variable.
- **GNOME Shell.** `@nodalia/gnome-shell` genera parciales Sass de color (4 modos) y de radios para la hoja de GNOME Shell 51.1. Se comprobó que `sassc`/libsass compila las tres variantes de la shell con ellos sobre el código fuente fijado por Nodalix OS; los tests unitarios comprueban que cada token existe y que no hay selectores. **No se ha visto en una sesión de GNOME Shell real**, ni se ha medido el contraste de lo que la shell dibuja con estos colores; solo cubre colores y radios (no tipografía, iconos ni formas de los widgets).
- **Qt Quick.** `NodaliaTheme.qml` se genera y se prueba estructuralmente (paletas, formato `#AARRGGBB`, curvas de easing). **No se ha ejecutado con Qt.**
- **Otros navegadores.** Solo se ha probado Chromium. Firefox y WebKit están sin probar.
- **Lectores de pantalla reales.** axe-core detecta una parte de los problemas; no sustituye a una prueba manual con Orca, NVDA o VoiceOver.
- **Regresión visual por píxeles.** No se hace: las fuentes no se incluyen y los sustitutos del sistema difieren entre máquinas, así que las comparaciones darían falsos positivos. Lo que sí se comprueba es estructura, estilos computados, contraste y accesibilidad.
- **El selector de icono (`nodalia-app-icon`) en macOS y Windows.** En Linux se ha visto en una ventana egui y en una GTK 4.22, claro y oscuro, y se ha comprobado el lanzador que escribe. El cambio del Dock y el de la barra de tareas solo se han compilado y revisado con clippy; nadie los ha visto en un Mac ni en un PC. Tampoco se ha visto el lanzador en una sesión de GNOME real.
- **Windows y macOS.** El código es multiplataforma, pero solo se ha ejecutado en Linux.

## Limitaciones conocidas

- El adaptador egui también ofrece los controles de ventana NDL. La aplicación gestiona las operaciones de su ventana. Qt Widgets aporta estilo. Los límites de Qt están en [Qt Widgets](integration/qt-widgets.md).
- No hay fuentes incluidas (los tokens nombran Inter y Sora, que caen a la del sistema si no están instaladas). Los 192 iconos añadidos después de Vortia no se han usado todavía en ninguna app: pueden necesitar ajustes al verlos en contexto. Ver [iconografía](iconography.md).
- Componentes no implementados: combobox con autocompletado, submenús, tablas ordenables, gestor de notificaciones, acoplamiento de paneles por arrastre. Ver [componentes](components.md).
- Capas, árbol de operaciones e historial aparecen como **composiciones en las demostraciones**, no como componentes empaquetados.
- Las acciones de GitHub usan etiquetas de versión mayor (`@v4`), no SHA fijados.
- No se han publicado paquetes; el flujo de release crea borradores y marca como pre-release cualquier etiqueta con guion.

## Pendiente, por prioridad

1. Integrar `nodalia-theme` en la primera app egui y revisar el resultado visualmente.
2. Revisar la hoja de Qt Widgets en Linux y Windows, y un token de altura para igualar campos numéricos y desplegables.
3. Verificar GTK y QML en apps reales y corregir lo que aparezca.
4. Integrar NDL en la primera app (ver [migración](migration.md)) y recoger fricciones.
5. Usar los iconos nuevos en las apps y corregir los que no funcionen; decidir la fuente incluida (ver [iconografía](iconography.md)).
6. Probar en Firefox y WebKit; añadir una pasada manual con lector de pantalla.
7. Componentes pendientes: combobox, submenús, tablas ordenables, notificaciones, acoplamiento.
8. Fijar acciones de CI por SHA; crear el proyecto en SonarQube y activar CodeRabbit si se desea.
9. Publicación de paquetes en un registro (solo con decisión explícita; hoy no hay publicación automática).


## Nodalia Cloud · piloto de servidor privado

Las pruebas locales de Python cubren el protocolo WebDAV, cuotas y revocación, dos carpetas independientes, rclone y facturación simulada. La prueba de navegador levanta una instancia efímera. Compose tiene una prueba de arranque y persistencia que necesita Docker. Sin validar aún el despliegue público, las plataformas de escritorio completas, el montaje FUSE, la coedición ni la facturación de producción. Sigue disponible la configuración sin cuenta.

En «Mi cuenta → Integraciones» se ha revisado la selección de los ocho proveedores y el envío de copias hasta la elección de destino en un navegador de escritorio y la vista de integraciones a 390 px. En una instancia local se han simulado las respuestas externas de Google Drive, Dropbox y OneDrive para comprobar la autorización, renovación, selección, transferencia y desconexión. Falta validar con clientes OAuth registrados y carpetas sincronizadas reales, incluidos Safari, iOS y Windows. Los métodos y límites figuran en la [guía del servidor](../packages/cloud/server/README.md#integraciones-de-la-cuenta).

## Piloto de Microsoft 365 en escritorio

El [conector opcional](../packages/cloud/microsoft/README.md) admite el inicio de sesión por navegador y la apertura de copias desde enlaces de OneDrive o SharePoint. Para libros de trabajo o estudios se entrega el XLSX al editor junto con la sesión de Excel para leer rangos y verificar cambios de valores sencillos por celda. La actualización por consultas no ofrece coautoría en directo. Se han ejecutado pruebas de Rust con transporte simulado y del panel compartido en macOS con dependencias locales. El registro en Entra y el dominio del editor se han comprobado. El intento real con una cuenta educativa se detuvo al pedir aprobación administrativa. El cliente distingue ese caso de una denegación de acceso al enlace y permite cambiar de cuenta. Quedan pendientes la verificación de la organización editora, un acceso real autorizado, la revisión visual y las pruebas con dos cuentas en cada plataforma.
