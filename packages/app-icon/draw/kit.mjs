// SPDX-License-Identifier: MIT
export const f=n=>+n.toFixed(2);
export const P=(d,fill,x='')=>`<path d="${d}" fill="${fill}"${x&&' '+x}/>`;
export const S=(d,c,w,x='')=>`<path d="${d}" fill="none" stroke="${c}" stroke-width="${w}" stroke-linecap="round" stroke-linejoin="round"${x&&' '+x}/>`;
export const C=(x,y,r,fill,a='')=>`<circle cx="${f(x)}" cy="${f(y)}" r="${r}" fill="${fill}"${a&&' '+a}/>`;
export const O=(x,y,r,c,w,a='')=>`<circle cx="${f(x)}" cy="${f(y)}" r="${r}" fill="none" stroke="${c}" stroke-width="${w}"${a&&' '+a}/>`;
export const E=(x,y,rx,ry,fill,a='')=>`<ellipse cx="${f(x)}" cy="${f(y)}" rx="${rx}" ry="${ry}" fill="${fill}"${a&&' '+a}/>`;
export const R=(x,y,w,h,r,fill,a='')=>`<rect x="${f(x)}" y="${f(y)}" width="${f(w)}" height="${f(h)}" rx="${r}" fill="${fill}"${a&&' '+a}/>`;
export const G=(t,...c)=>`<g transform="${t}">${c.flat(9).join('')}</g>`;
export const rot=(a,x=256,y=256)=>`rotate(${a} ${x} ${y})`;
export const rad=a=>a*Math.PI/180;
export const pt=(cx,cy,r,a)=>[f(cx+r*Math.cos(rad(a))),f(cy+r*Math.sin(rad(a)))];
let uid=0;
export const clip=(shape,...c)=>{const id='k'+(uid++);return `<clipPath id="${id}">${shape}</clipPath><g clip-path="url(#${id})">${c.flat(9).join('')}</g>`};
// The rim keeps the tile's outline where the drawing is white at the edge and so is what is behind it.
const rim=c=>`<rect x="5" y="5" width="502" height="502" rx="107" fill="none" stroke="${c}" stroke-width="10"/>`;
export const tile=(bg,...c)=>`<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 512 512"><clipPath id="T"><rect width="512" height="512" rx="112"/></clipPath><g clip-path="url(#T)" opacity=".999"><rect width="512" height="512" fill="${bg}"/>${c.flat(9).join('')}${bg=='#182131'?rim('#3A4A66'):rim('#10131C" stroke-opacity=".15')}</g></svg>`.replace(/([("#])T(?=["')])/g,`$1T${uid++}`);
export const SUITES=[['Creator',['lienzo','pluma','toma','luz','pulso','pliego','trama','anima','orbe','relieve','onda']],['Office',['letra','celdas','lamina','papel']],['Engineering',['torno','forja','vortia','circuito','abaco','codigo','atlas']],['Enterprise',['agora','hito']],['Día a día',['vinilo','buzon','brujula','lumbre']]];
export const NAMES={lienzo:'Lienzo',pluma:'Pluma',toma:'Toma',luz:'Luz',pulso:'Pulso',pliego:'Pliego',trama:'Trama',anima:'Ánima',orbe:'Orbe',relieve:'Relieve',onda:'Onda',letra:'Letra',celdas:'Celdas',lamina:'Lámina',papel:'Papel',torno:'Torno',forja:'Forja',vortia:'Vortia',circuito:'Circuito',abaco:'Ábaco',codigo:'Código',atlas:'Atlas',agora:'Ágora',hito:'Hito',vinilo:'Vinilo',buzon:'Buzón',brujula:'Brújula',lumbre:'Lumbre'};
