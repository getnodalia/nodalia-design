// The Nodalia suite icons: original drawings, one per tool, for every suite and for the system.
// Each one is drawn once and works in both finishes (see kit.mjs and docs/iconography.md). An icon
// for something the functional set already draws keeps that icon's name.
import audio from './audio.mjs';
import creator from './creator.mjs';
import engineering from './engineering.mjs';
import enterprise from './enterprise.mjs';
import modules from './modules.mjs';
import office from './office.mjs';
import system from './system.mjs';

/** Every icon by the suite it was drawn for. Any app can use any of them. */
export const DRAWINGS = { creator: { ...creator, ...audio }, office, engineering: { ...engineering, ...modules }, enterprise, system };
