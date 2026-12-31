//! Thumbnails of the files on a Home screen's Recent list, for every Nodalia app.
//!
//! The app says how to draw one file ([`Renderer`]); this module does the rest, cheaply:
//!
//! - **Never on the UI thread.** One background thread draws the files asked for, one at a time,
//!   and exits when the queue is empty. A panic in the renderer becomes "no thumbnail" for that
//!   file.
//! - **Cached on disk**, in the user's cache folder (`…/nodalia/<app>/thumbs`), keyed by the
//!   file's path, size and modification time: a file that changed is drawn again, an unchanged
//!   one costs a few kilobytes of reading, not a render. Only pictures are kept there: a file that
//!   could not be drawn is tried again at the next launch, so a failure never outlives its cause.
//! - **Patient.** A file the app may not read yet (macOS asks before an app reads Downloads or
//!   Documents, a download or a sync still holds the file) is tried again while its card is on
//!   screen, a little later each time.
//! - **Bounded.** At most [`MAX_ENTRIES`] files and [`MAX_BYTES`] bytes on disk (least recently
//!   used go first), at most [`MAX_TEXTURES`] textures in memory, each at most [`SIZE`] pixels on
//!   its longer side. Older versions of a changed file are deleted when the new one is written.
//! - **Optional.** [`Thumbs::set_enabled`] turns it all off (the card shows its file glyph),
//!   [`Thumbs::clear`] empties the cache, and [`settings_ui`] is the Preferences row for both.
//! - **Safe.** The cache is only a cache: a corrupt, truncated or foreign file is ignored and
//!   replaced, and every size read from it is checked before anything is allocated.
//!
//! Wasm has no files or threads: there [`Thumbs::get`] always answers `None` and the cards keep
//! their glyph.
//!
//! ```ignore
//! // Once, in the app's state:
//! let thumbs = Thumbs::new("pluma", Arc::new(|path| draw(path)));
//! // Every frame the Home screen is drawn:
//! let thumb = thumbs.get(ctx, path); // goes to `Recent::thumb`
//! ```

use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant, SystemTime};

use egui::{ColorImage, Context, TextureHandle, TextureId, TextureOptions, Vec2};

/// The longer side of a thumbnail, in pixels: enough for a 2x card, small enough that twelve of
/// them are about two megabytes of memory.
pub const SIZE: u32 = 256;

/// The longer side of a large picture ([`Thumbs::large`]), in pixels: the last document of an office
/// Home, 420 points wide on a 2x screen.
pub const LARGE: u32 = 900;

/// Most large pictures the disk cache keeps: Home shows one, so a few cover going back and forth.
pub const MAX_LARGE: usize = 4;

/// Most files the disk cache keeps.
pub const MAX_ENTRIES: usize = 300;

/// Most bytes the disk cache keeps.
pub const MAX_BYTES: u64 = 32 * 1024 * 1024;

/// Most textures kept in memory at once.
pub const MAX_TEXTURES: usize = 32;

/// Files larger than this are not drawn: opening them would cost more than the thumbnail is worth.
pub const MAX_FILE_BYTES: u64 = 256 * 1024 * 1024;

const MAGIC: &[u8; 4] = b"NTH1";
const HEADER: usize = 12;

/// A drawn thumbnail: straight (not premultiplied) RGBA, 8 bits per channel, row by row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Thumbnail {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

impl Thumbnail {
    /// A thumbnail from pixels, or `None` when the size and the data disagree, or it is empty or
    /// larger than [`LARGE`].
    pub fn new(width: u32, height: u32, rgba: Vec<u8>) -> Option<Self> {
        let want = (width as usize)
            .checked_mul(height as usize)?
            .checked_mul(4)?;
        let ok = width > 0 && height > 0 && width.max(height) <= LARGE && rgba.len() == want;
        ok.then_some(Self {
            width,
            height,
            rgba,
        })
    }

    /// `rgba` (any size) scaled down to fit [`SIZE`] by averaging the pixels each one covers, or
    /// as it is when it already fits. `None` for empty or inconsistent input. Use it when the
    /// app only has a full-size picture.
    pub fn fit(width: u32, height: u32, rgba: &[u8]) -> Option<Self> {
        Self::fit_to(SIZE, width, height, rgba)
    }

    /// [`fit`](Self::fit) to another longer side, at most [`LARGE`]: what a [`Thumbs::large`]
    /// renderer returns.
    pub fn fit_to(side: u32, width: u32, height: u32, rgba: &[u8]) -> Option<Self> {
        let side = side.clamp(1, LARGE);
        let want = (width as usize)
            .checked_mul(height as usize)?
            .checked_mul(4)?;
        if width == 0 || height == 0 || rgba.len() != want {
            return None;
        }
        let longer = width.max(height);
        if longer <= side {
            return Self::new(width, height, rgba.to_vec());
        }
        let scale = f64::from(side) / f64::from(longer);
        let w = ((f64::from(width) * scale).round() as u32).clamp(1, side);
        let h = ((f64::from(height) * scale).round() as u32).clamp(1, side);
        let mut out = Vec::with_capacity(w as usize * h as usize * 4);
        for y in 0..h {
            let y0 = (u64::from(y) * u64::from(height) / u64::from(h)) as usize;
            let y1 = ((u64::from(y) + 1) * u64::from(height)).div_ceil(u64::from(h)) as usize;
            let y1 = y1.clamp(y0 + 1, height as usize);
            for x in 0..w {
                let x0 = (u64::from(x) * u64::from(width) / u64::from(w)) as usize;
                let x1 = ((u64::from(x) + 1) * u64::from(width)).div_ceil(u64::from(w)) as usize;
                let x1 = x1.clamp(x0 + 1, width as usize);
                let mut sum = [0u64; 4];
                for yy in y0..y1 {
                    for xx in x0..x1 {
                        let at = (yy * width as usize + xx) * 4;
                        // Colours are weighted by their alpha so a transparent pixel adds no tint.
                        let a = u64::from(rgba.get(at + 3).copied().unwrap_or(0));
                        for (c, s) in sum.iter_mut().take(3).enumerate() {
                            *s += u64::from(rgba.get(at + c).copied().unwrap_or(0)) * a;
                        }
                        sum[3] += a;
                    }
                }
                let n = ((y1 - y0) * (x1 - x0)) as u64;
                let alpha = sum[3];
                for s in sum.iter().take(3) {
                    out.push(s.checked_div(alpha).unwrap_or(0) as u8);
                }
                out.push((alpha / n.max(1)) as u8);
            }
        }
        Self::new(w, h, out)
    }
}

/// How an app draws one file: `None` when it cannot (not its format, damaged, too complex). It
/// runs on the background thread, so it may take its time, but it must not touch the UI.
pub type Renderer = Arc<dyn Fn(&Path) -> Option<Thumbnail> + Send + Sync>;

/// A file as it was when its thumbnail was asked for.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct Key {
    path: String,
    len: u64,
    modified_ns: u128,
}

fn key_of(path: &str) -> Option<Key> {
    let meta = std::fs::metadata(path).ok()?;
    if !meta.is_file() {
        return None;
    }
    let modified_ns = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(SystemTime::UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_nanos());
    Some(Key {
        path: path.to_string(),
        len: meta.len(),
        modified_ns,
    })
}

/// FNV-1a, 64 bits: a stable name for a cache file, not a security measure.
fn fnv(bytes: &[u8], mut hash: u64) -> u64 {
    for b in bytes {
        hash ^= u64::from(*b);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

const FNV_START: u64 = 0xcbf2_9ce4_8422_2325;

impl Key {
    fn path_hash(&self) -> u64 {
        fnv(self.path.as_bytes(), FNV_START)
    }

    /// `<hash of the path>-<hash of path, size and time>.thm`: the first half groups the versions
    /// of one file so the old ones can be deleted.
    fn file_name(&self) -> String {
        let path = self.path_hash();
        let state = fnv(&self.len.to_le_bytes(), path);
        let state = fnv(&self.modified_ns.to_le_bytes(), state);
        format!("{path:016x}-{state:016x}.thm")
    }
}

/// How asking for one file ended.
enum Outcome {
    Drawn(Thumbnail),
    /// Read, and the app cannot draw it.
    Nothing,
    /// Not read: no permission yet, or something else holds the file.
    Unreadable,
}

struct Done {
    key: Key,
    outcome: Outcome,
}

/// What a card shows for a file.
enum Shown {
    /// Asked for and not back yet; `tries` is how often the file could not be read before.
    Drawing {
        tries: u32,
    },
    Picture(TextureHandle, Vec2),
    Nothing,
    /// Could not be read: asked for again at `again`.
    Waiting {
        tries: u32,
        again: Instant,
    },
}

/// How long to wait before the next try of a file that could not be read `tries` times: 1 s, 2 s,
/// 4 s… up to a minute.
fn retry_after(tries: u32) -> Duration {
    Duration::from_secs(1u64 << tries.saturating_sub(1).min(6)).min(Duration::from_secs(60))
}

#[derive(Default)]
struct Shared {
    queue: VecDeque<Key>,
    done: Vec<Done>,
    running: bool,
}

/// The Recent list's thumbnails: ask with [`get`](Self::get) every frame, it answers at once.
pub struct Thumbs {
    renderer: Renderer,
    dir: Option<PathBuf>,
    enabled: bool,
    shared: Arc<Mutex<Shared>>,
    shown: HashMap<Key, Shown>,
    /// Keys in the order they were last asked for, oldest first.
    used: VecDeque<Key>,
    pruned: bool,
    limits: Limits,
}

/// How big the pictures are and how many are kept.
#[derive(Clone, Copy)]
struct Limits {
    side: u32,
    entries: usize,
    textures: usize,
}

const SMALL_LIMITS: Limits = Limits {
    side: SIZE,
    entries: MAX_ENTRIES,
    textures: MAX_TEXTURES,
};

impl Thumbs {
    /// The thumbnails of the app named `app` (`"pluma"`), drawn by `renderer`, cached under the
    /// user's cache folder. Enabled.
    pub fn new(app: &str, renderer: Renderer) -> Self {
        Self::in_dir(cache_dir(app), renderer)
    }

    /// Large pictures, up to [`LARGE`] pixels, for the one document a Home shows big. `renderer`
    /// scales with [`Thumbnail::fit_to`]. A cache of its own beside the small ones, of
    /// [`MAX_LARGE`] files.
    pub fn large(app: &str, renderer: Renderer) -> Self {
        Self::large_in_dir(
            cache_dir(app).map(|d| d.with_file_name("previews")),
            renderer,
        )
    }

    /// Like [`new`](Self::new) with pictures up to `side` pixels (from [`SIZE`] to [`LARGE`]),
    /// for a Home that shows its recent files bigger than a card. `renderer` scales with
    /// [`Thumbnail::fit_to`]. A cache of its own beside the small ones.
    pub fn sized(app: &str, side: u32, renderer: Renderer) -> Self {
        let dir = cache_dir(app).map(|d| d.with_file_name(format!("thumbs-{side}")));
        Self::sized_in_dir(dir, side, renderer)
    }

    /// Like [`sized`](Self::sized) with the cache in `dir` (`None`: memory only).
    pub fn sized_in_dir(dir: Option<PathBuf>, side: u32, renderer: Renderer) -> Self {
        Self {
            limits: Limits {
                side: side.clamp(SIZE, LARGE),
                ..SMALL_LIMITS
            },
            ..Self::in_dir(dir, renderer)
        }
    }

    /// Like [`large`](Self::large) with the cache in `dir` (`None`: memory only).
    pub fn large_in_dir(dir: Option<PathBuf>, renderer: Renderer) -> Self {
        Self {
            limits: Limits {
                side: LARGE,
                entries: MAX_LARGE,
                textures: 2,
            },
            ..Self::in_dir(dir, renderer)
        }
    }

    /// Like [`new`](Self::new) with the cache in `dir` (`None`: no disk cache, memory only).
    pub fn in_dir(dir: Option<PathBuf>, renderer: Renderer) -> Self {
        Self {
            renderer,
            dir,
            enabled: true,
            shared: Arc::default(),
            shown: HashMap::new(),
            used: VecDeque::new(),
            pruned: false,
            limits: SMALL_LIMITS,
        }
    }

    pub fn enabled(&self) -> bool {
        self.enabled
    }

    /// Turn thumbnails on or off. Off, [`get`](Self::get) answers `None`, nothing is drawn and the
    /// textures in memory are released; the disk cache stays until [`clear`](Self::clear).
    pub fn set_enabled(&mut self, on: bool) {
        self.enabled = on;
        if !on {
            self.forget();
        }
    }

    /// The thumbnail of `path` (its texture and its size in points) once it is ready; the first
    /// call for a file starts it. Cheap: a file's state and a map lookup.
    pub fn get(&mut self, ctx: &Context, path: &str) -> Option<(TextureId, Vec2)> {
        if !self.enabled || cfg!(target_arch = "wasm32") {
            return None;
        }
        self.receive(ctx);
        let key = key_of(path)?;
        self.touch(&key);
        let tries = match self.shown.get(&key) {
            Some(Shown::Picture(tex, size)) => return Some((tex.id(), *size)),
            Some(Shown::Drawing { .. } | Shown::Nothing) => return None,
            Some(Shown::Waiting { tries, again }) => {
                let left = again.saturating_duration_since(Instant::now());
                if !left.is_zero() {
                    ctx.request_repaint_after(left);
                    return None;
                }
                *tries
            }
            None => 0,
        };
        // An older version of the same file goes when the new one is asked for.
        self.shown.retain(|k, _| k.path != key.path);
        self.shown.insert(key.clone(), Shown::Drawing { tries });
        if key.len <= MAX_FILE_BYTES {
            self.ask(ctx, key);
        }
        None
    }

    /// Delete every cached thumbnail. Returns the bytes freed.
    pub fn clear(&mut self) -> u64 {
        self.forget();
        let Some(dir) = &self.dir else { return 0 };
        let mut freed = 0;
        for (path, size, _) in entries(dir) {
            if std::fs::remove_file(&path).is_ok() {
                freed += size;
            }
        }
        freed
    }

    /// The bytes the disk cache holds.
    pub fn cache_bytes(&self) -> u64 {
        self.dir
            .as_deref()
            .map_or(0, |d| entries(d).iter().map(|e| e.1).sum())
    }

    /// Textures in memory (for tests and diagnostics).
    pub fn textures(&self) -> usize {
        self.shown
            .values()
            .filter(|s| matches!(s, Shown::Picture(..)))
            .count()
    }

    fn forget(&mut self) {
        self.shown.clear();
        self.used.clear();
        lock(&self.shared).queue.clear();
    }

    fn touch(&mut self, key: &Key) {
        if let Some(i) = self.used.iter().position(|k| k == key) {
            self.used.remove(i);
        }
        self.used.push_back(key.clone());
        while self.used.len() > self.limits.textures {
            if let Some(old) = self.used.pop_front() {
                self.shown.remove(&old);
            }
        }
    }

    fn receive(&mut self, ctx: &Context) {
        let done = std::mem::take(&mut lock(&self.shared).done);
        for Done { key, outcome } in done {
            // A file asked for again with a newer state, or forgotten, has no use for this one.
            let Some(Shown::Drawing { tries }) = self.shown.get(&key) else {
                continue;
            };
            let shown = match outcome {
                Outcome::Drawn(t) => {
                    let size = Vec2::new(t.width as f32, t.height as f32);
                    let image = ColorImage::from_rgba_unmultiplied(
                        [t.width as usize, t.height as usize],
                        &t.rgba,
                    );
                    let name = format!("nodalia-thumb {}", key.path);
                    Shown::Picture(ctx.load_texture(name, image, TextureOptions::LINEAR), size)
                }
                Outcome::Nothing => Shown::Nothing,
                Outcome::Unreadable => {
                    let tries = tries.saturating_add(1);
                    Shown::Waiting {
                        tries,
                        again: Instant::now() + retry_after(tries),
                    }
                }
            };
            self.shown.insert(key, shown);
        }
    }

    fn ask(&mut self, ctx: &Context, key: Key) {
        let spawn = {
            let mut shared = lock(&self.shared);
            shared.queue.push_back(key);
            !std::mem::replace(&mut shared.running, true)
        };
        if !spawn {
            return;
        }
        let shared = Arc::clone(&self.shared);
        let renderer = Arc::clone(&self.renderer);
        let dir = self.dir.clone();
        let prune = !std::mem::replace(&mut self.pruned, true);
        let ctx = ctx.clone();
        let limits = self.limits;
        let started = std::thread::Builder::new()
            .name("nodalia-thumbs".into())
            .spawn(move || worker(&shared, &renderer, dir.as_deref(), limits, prune, &ctx));
        if started.is_err() {
            // No thread to be had: the cards keep their glyph.
            let mut shared = lock(&self.shared);
            shared.running = false;
            shared.queue.clear();
        }
    }
}

fn lock(shared: &Mutex<Shared>) -> std::sync::MutexGuard<'_, Shared> {
    shared.lock().unwrap_or_else(PoisonError::into_inner)
}

fn worker(
    shared: &Mutex<Shared>,
    renderer: &Renderer,
    dir: Option<&Path>,
    limits: Limits,
    prune_first: bool,
    ctx: &Context,
) {
    if let (true, Some(dir)) = (prune_first, dir) {
        prune(dir, limits.entries, MAX_BYTES);
    }
    loop {
        let key = {
            let mut s = lock(shared);
            match s.queue.pop_front() {
                Some(key) => key,
                None => {
                    s.running = false;
                    return;
                }
            }
        };
        let outcome = draw(renderer, dir, limits, &key);
        lock(shared).done.push(Done { key, outcome });
        ctx.request_repaint();
    }
}

/// The picture of `key` from the disk cache, or drawn now and kept there.
fn draw(renderer: &Renderer, dir: Option<&Path>, limits: Limits, key: &Key) -> Outcome {
    if let Some(thumb) = cached(dir, key) {
        return Outcome::Drawn(thumb);
    }
    let path = Path::new(&key.path);
    if !readable(path) {
        return Outcome::Unreadable;
    }
    let drawn = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| renderer(path)))
        .ok()
        .flatten()
        // A renderer that ignores the size limit gets scaled down, not trusted.
        .and_then(|t| Thumbnail::fit_to(limits.side, t.width, t.height, &t.rgba));
    match drawn {
        Some(thumb) => {
            store(dir, key, &thumb);
            // Large pictures are megabytes each, so their few are kept few as they are written.
            if let (true, Some(dir)) = (limits.side > SIZE, dir) {
                prune(dir, limits.entries, MAX_BYTES);
            }
            Outcome::Drawn(thumb)
        }
        None => Outcome::Nothing,
    }
}

/// Can the file's contents be read right now? Its size and dates can be seen without permission
/// to read it, so they do not tell.
fn readable(path: &Path) -> bool {
    use std::io::Read;
    std::fs::File::open(path).is_ok_and(|mut f| f.read(&mut [0u8; 1]).is_ok())
}

// --- Drawing without a renderer ---------------------------------------------------------------

/// Largest side of the canvas [`paint`] draws on, in points.
pub const MAX_CANVAS: u32 = 2048;

/// A thumbnail drawn with an egui [`Painter`](egui::Painter), off screen and without a GPU: for
/// apps whose documents are only ever painted by egui (a sheet, a schematic, a formula document)
/// and so have no renderer of their own to call from the background thread.
///
/// `draw` gets a painter and the canvas rectangle, `width` x `height` points from the origin, over
/// `background`; the result is scaled down to [`SIZE`]. `fonts` are the app's (`None`: egui's).
/// It may run more than once. Textures `draw` loads through the painter's context work; paint
/// callbacks are skipped. `None` for an empty canvas or one larger than [`MAX_CANVAS`].
pub fn paint(
    width: u32,
    height: u32,
    fonts: Option<egui::FontDefinitions>,
    background: egui::Color32,
    draw: impl FnMut(&egui::Painter, egui::Rect),
) -> Option<Thumbnail> {
    paint_scaled(width, height, 1.0, SIZE, fonts, background, draw)
}

/// [`paint`] at `scale` pixels per point (1 to 4), scaled down to `side` pixels: for a large
/// picture whose text must stay sharp.
pub fn paint_scaled(
    width: u32,
    height: u32,
    scale: f32,
    side: u32,
    fonts: Option<egui::FontDefinitions>,
    background: egui::Color32,
    mut draw: impl FnMut(&egui::Painter, egui::Rect),
) -> Option<Thumbnail> {
    let scale = if scale.is_finite() {
        scale.clamp(1.0, 4.0)
    } else {
        1.0
    };
    let pixels_of = |points: u32| (points as f32 * scale).round() as u32;
    if width == 0
        || height == 0
        || width.max(height) > MAX_CANVAS
        || pixels_of(width.max(height)) > MAX_CANVAS
    {
        return None;
    }
    let ctx = Context::default();
    if let Some(fonts) = fonts {
        ctx.set_fonts(fonts);
    }
    let canvas =
        egui::Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(width as f32, height as f32));
    let mut input = egui::RawInput {
        screen_rect: Some(canvas),
        ..Default::default()
    };
    if let Some(viewport) = input.viewports.get_mut(&egui::ViewportId::ROOT) {
        viewport.native_pixels_per_point = Some(scale);
    }
    let mut output = ctx.run_ui(input, |ui| {
        let layer = egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("thumbnail"));
        draw(&ui.ctx().layer_painter(layer), canvas);
    });
    let mut textures: HashMap<TextureId, ColorImage> = HashMap::new();
    for (id, deltas) in std::mem::take(&mut output.textures_delta.set) {
        for delta in deltas {
            apply_delta(&mut textures, id, &delta);
        }
    }
    output.textures_delta.clear();
    let (width, height) = (pixels_of(width), pixels_of(height));
    let (w, h) = (width as usize, height as usize);
    // Premultiplied, like everything egui hands over.
    let mut pixels = vec![background; w * h];
    for primitive in ctx.tessellate(output.shapes, scale) {
        let egui::epaint::Primitive::Mesh(mut mesh) = primitive.primitive else {
            continue;
        };
        if let Some(texture) = textures.get(&mesh.texture_id) {
            for v in &mut mesh.vertices {
                v.pos = (v.pos.to_vec2() * scale).to_pos2();
            }
            let clip = primitive.clip_rect * scale;
            fill_mesh(&mut pixels, w, h, &mesh, texture, clip);
        }
    }
    let rgba: Vec<u8> = pixels
        .iter()
        .flat_map(|p| p.to_srgba_unmultiplied())
        .collect();
    Thumbnail::fit_to(side, width, height, &rgba)
}

/// A whole texture, or a patch of one that is already here.
fn apply_delta(
    textures: &mut HashMap<TextureId, ColorImage>,
    id: TextureId,
    delta: &egui::epaint::ImageDelta,
) {
    let egui::ImageData::Color(image) = &delta.image;
    let Some([x, y]) = delta.pos else {
        textures.insert(id, ColorImage::clone(image));
        return;
    };
    let Some(whole) = textures.get_mut(&id) else {
        return;
    };
    let [w, h] = image.size;
    if w == 0 || x + w > whole.size[0] || y + h > whole.size[1] {
        return;
    }
    let stride = whole.size[0];
    for (row, line) in image.pixels.chunks_exact(w).enumerate() {
        let at = (y + row) * stride + x;
        if let Some(into) = whole.pixels.get_mut(at..at + w) {
            into.copy_from_slice(line);
        }
    }
}

/// Fill a mesh's triangles, blending over what is there. A pixel belongs to the triangle that
/// holds its centre; one on an edge shared by two triangles is painted once (the top-left rule).
fn fill_mesh(
    pixels: &mut [egui::Color32],
    w: usize,
    h: usize,
    mesh: &egui::Mesh,
    texture: &ColorImage,
    clip: egui::Rect,
) {
    // `as usize` saturates: a negative or absent bound becomes 0, a huge one the canvas's edge.
    let clip_x = (
        clip.min.x.round() as usize,
        (clip.max.x.round() as usize).min(w),
    );
    let clip_y = (
        clip.min.y.round() as usize,
        (clip.max.y.round() as usize).min(h),
    );
    for corner in mesh.indices.chunks_exact(3) {
        let vertex = |i: usize| {
            corner
                .get(i)
                .and_then(|v| mesh.vertices.get(*v as usize))
                .copied()
        };
        let (Some(a), Some(mut b), Some(mut c)) = (vertex(0), vertex(1), vertex(2)) else {
            continue;
        };
        let mut area = cross(a.pos, b.pos, c.pos);
        if !area.is_finite() || area == 0.0 {
            continue;
        }
        if area < 0.0 {
            std::mem::swap(&mut b, &mut c);
            area = -area;
        }
        let min = a.pos.min(b.pos).min(c.pos);
        let max = a.pos.max(b.pos).max(c.pos);
        let xs = (min.x.floor() as usize).max(clip_x.0)..(max.x.ceil() as usize).min(clip_x.1);
        let ys = (min.y.floor() as usize).max(clip_y.0)..(max.y.ceil() as usize).min(clip_y.1);
        let edges = [(b.pos, c.pos), (c.pos, a.pos), (a.pos, b.pos)];
        for y in ys {
            for x in xs.clone() {
                let p = egui::Pos2::new(x as f32 + 0.5, y as f32 + 0.5);
                let k = edges.map(|(from, to)| cross(from, to, p));
                let inside = k.iter().zip(&edges).all(|(k, (from, to))| {
                    let top_left = to.y < from.y || (to.y == from.y && to.x > from.x);
                    *k > 0.0 || (*k == 0.0 && top_left)
                });
                if !inside {
                    continue;
                }
                let [ka, kb, kc] = k.map(|v| v / area);
                let uv = a.uv.to_vec2() * ka + b.uv.to_vec2() * kb + c.uv.to_vec2() * kc;
                let texel = sample(texture, uv);
                let (ca, cb, cc) = (a.color.to_array(), b.color.to_array(), c.color.to_array());
                let Some(under) = pixels.get_mut(y * w + x) else {
                    continue;
                };
                let source: [f32; 4] = std::array::from_fn(|i| {
                    let tint =
                        f32::from(ca[i]) * ka + f32::from(cb[i]) * kb + f32::from(cc[i]) * kc;
                    tint * texel[i] / 255.0
                });
                let keep = 1.0 - source[3] / 255.0;
                let old = under.to_array();
                // `as u8` saturates.
                let [r, g, b_, a_] =
                    std::array::from_fn(|i| (source[i] + f32::from(old[i]) * keep).round() as u8);
                *under = egui::Color32::from_rgba_premultiplied(r, g, b_, a_);
            }
        }
    }
}

/// Twice the signed area of the triangle: positive when `p` is to the right of `a` → `b` as seen
/// with y growing down.
fn cross(a: egui::Pos2, b: egui::Pos2, p: egui::Pos2) -> f32 {
    (b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x)
}

/// The texture at `uv` (0 to 1), between its four nearest texels.
fn sample(texture: &ColorImage, uv: Vec2) -> [f32; 4] {
    let [w, h] = texture.size;
    if w == 0 || h == 0 {
        return [0.0; 4];
    }
    let x = (uv.x * w as f32 - 0.5).clamp(0.0, (w - 1) as f32);
    let y = (uv.y * h as f32 - 0.5).clamp(0.0, (h - 1) as f32);
    let (x0, y0) = (x as usize, y as usize);
    let (fx, fy) = (x - x0 as f32, y - y0 as f32);
    let at = |x: usize, y: usize| {
        texture
            .pixels
            .get(y.min(h - 1) * w + x.min(w - 1))
            .map_or([0; 4], |c| c.to_array())
    };
    let near = [
        at(x0, y0),
        at(x0 + 1, y0),
        at(x0, y0 + 1),
        at(x0 + 1, y0 + 1),
    ];
    let weight = [
        (1.0 - fx) * (1.0 - fy),
        fx * (1.0 - fy),
        (1.0 - fx) * fy,
        fx * fy,
    ];
    std::array::from_fn(|i| {
        near.iter()
            .zip(weight)
            .map(|(c, k)| f32::from(c[i]) * k)
            .sum()
    })
}

// --- The disk cache ---------------------------------------------------------------------------

/// `<cache>/nodalia/<app>/thumbs`: `~/.cache` (or `$XDG_CACHE_HOME`) on Linux and BSD,
/// `~/Library/Caches` on macOS, `%LOCALAPPDATA%` on Windows.
pub fn cache_dir(app: &str) -> Option<PathBuf> {
    if app.is_empty() || app.contains(['/', '\\']) || app.contains("..") {
        return None;
    }
    let env = |name: &str| {
        std::env::var_os(name)
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
    };
    let base = if cfg!(target_os = "windows") {
        env("LOCALAPPDATA")?
    } else if cfg!(target_os = "macos") {
        env("HOME")?.join("Library").join("Caches")
    } else {
        env("XDG_CACHE_HOME").or_else(|| env("HOME").map(|h| h.join(".cache")))?
    };
    Some(base.join("nodalia").join(app).join("thumbs"))
}

/// The cached picture of `key`, if there is a usable one on disk.
fn cached(dir: Option<&Path>, key: &Key) -> Option<Thumbnail> {
    let file = dir?.join(key.file_name());
    let parsed = decode(&std::fs::read(&file).ok()?)?;
    // Used: it moves to the back of the line for the next pruning.
    if let Ok(f) = std::fs::File::options().write(true).open(&file) {
        let _ = f.set_modified(SystemTime::now());
    }
    Some(parsed)
}

fn store(dir: Option<&Path>, key: &Key, thumb: &Thumbnail) {
    let Some(dir) = dir else { return };
    if std::fs::create_dir_all(dir).is_err() {
        return;
    }
    // Older versions of this file are of no use any more.
    let prefix = format!("{:016x}-", key.path_hash());
    for (path, _, _) in entries(dir) {
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if name.starts_with(&prefix) {
            let _ = std::fs::remove_file(&path);
        }
    }
    let name = key.file_name();
    let tmp = dir.join(format!("{name}.tmp{}", std::process::id()));
    if std::fs::write(&tmp, encode(thumb)).is_ok()
        && std::fs::rename(&tmp, dir.join(&name)).is_err()
    {
        let _ = std::fs::remove_file(&tmp);
    }
}

fn encode(thumb: &Thumbnail) -> Vec<u8> {
    let mut out = Vec::with_capacity(HEADER + thumb.rgba.len());
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&thumb.width.to_le_bytes());
    out.extend_from_slice(&thumb.height.to_le_bytes());
    out.extend_from_slice(&thumb.rgba);
    out
}

/// `None` is anything that is not a picture, the "no thumbnail" marks (0 x 0) of earlier versions
/// among them: those files are tried again.
fn decode(bytes: &[u8]) -> Option<Thumbnail> {
    if bytes.get(..4)? != MAGIC {
        return None;
    }
    let w = u32::from_le_bytes(bytes.get(4..8)?.try_into().ok()?);
    let h = u32::from_le_bytes(bytes.get(8..12)?.try_into().ok()?);
    let data = bytes.get(HEADER..)?;
    Thumbnail::new(w, h, data.to_vec())
}

/// The cache files: path, size, last use.
fn entries(dir: &Path) -> Vec<(PathBuf, u64, SystemTime)> {
    let Ok(read) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    read.filter_map(Result::ok)
        .filter_map(|e| {
            let meta = e.metadata().ok()?;
            meta.is_file().then(|| {
                (
                    e.path(),
                    meta.len(),
                    meta.modified().unwrap_or(SystemTime::UNIX_EPOCH),
                )
            })
        })
        .collect()
}

/// Delete the least recently used files until at most `max_entries` and `max_bytes` remain.
/// Returns how many were deleted.
pub fn prune(dir: &Path, max_entries: usize, max_bytes: u64) -> usize {
    let mut all = entries(dir);
    all.sort_by_key(|e| std::cmp::Reverse(e.2)); // newest first
    let mut kept = 0usize;
    let mut bytes = 0u64;
    let mut removed = 0;
    for (path, size, _) in all {
        if kept < max_entries && bytes.saturating_add(size) <= max_bytes {
            kept += 1;
            bytes += size;
        } else if std::fs::remove_file(&path).is_ok() {
            removed += 1;
        }
    }
    removed
}

// --- Preferences ------------------------------------------------------------------------------

/// The words of the Preferences row, in the app's language.
pub struct SettingsLabels<'a> {
    /// "Show thumbnails of recent files".
    pub toggle: &'a str,
    /// "Clear thumbnail cache".
    pub clear: &'a str,
    /// "{size} on disk": `size` already formatted ("3.2 MB").
    pub on_disk: &'a dyn Fn(&str) -> String,
}

/// What the Preferences row changed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SettingsChange {
    /// The switch was flipped: persist [`Thumbs::enabled`].
    pub toggled: bool,
    /// The cache was emptied.
    pub cleared: bool,
}

/// The two Preferences controls every app shows the same way: a switch and a button that empties
/// the cache, with its size beside it. Plain egui widgets, so the app's own style applies.
pub fn settings_ui(
    ui: &mut egui::Ui,
    thumbs: &mut Thumbs,
    labels: &SettingsLabels,
) -> SettingsChange {
    let mut change = SettingsChange::default();
    let mut on = thumbs.enabled();
    if ui.checkbox(&mut on, labels.toggle).changed() {
        thumbs.set_enabled(on);
        change.toggled = true;
    }
    ui.horizontal(|ui| {
        if ui.button(labels.clear).clicked() {
            thumbs.clear();
            change.cleared = true;
        }
        ui.weak((labels.on_disk)(&size_text(thumbs.cache_bytes())));
    });
    change
}

/// `1.5 MB`, `320 KB`, `0 B`.
pub fn size_text(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    let b = bytes as f64;
    if b < KB {
        format!("{bytes} B")
    } else if b < KB * KB {
        format!("{:.0} KB", b / KB)
    } else {
        format!("{:.1} MB", b / (KB * KB))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn scratch(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("nodalia-thumbs-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn solid(w: u32, h: u32, v: u8) -> Thumbnail {
        Thumbnail::new(w, h, vec![v; (w * h * 4) as usize]).unwrap()
    }

    #[test]
    fn a_thumbnail_round_trips_through_the_cache_format() {
        let t = solid(3, 2, 200);
        assert_eq!(decode(&encode(&t)), Some(t));
    }

    #[test]
    fn hostile_cache_files_are_ignored() {
        assert_eq!(decode(b""), None);
        assert_eq!(decode(b"NTH1"), None);
        assert_eq!(decode(b"XXXX\0\0\0\0\0\0\0\0"), None);
        let mut big = encode(&solid(2, 2, 1));
        big[4..8].copy_from_slice(&u32::MAX.to_le_bytes());
        assert_eq!(decode(&big), None);
        let mut short = encode(&solid(4, 4, 1));
        short.truncate(short.len() - 1);
        assert_eq!(decode(&short), None);
        assert_eq!(decode(b"NTH1\0\0\0\0\0\0\0\0"), None, "the old mark");
    }

    #[test]
    fn new_rejects_mismatched_and_oversized_pixels() {
        assert!(Thumbnail::new(0, 4, vec![]).is_none());
        assert!(Thumbnail::new(2, 2, vec![0; 15]).is_none());
        assert!(Thumbnail::new(LARGE + 1, 1, vec![0; ((LARGE + 1) * 4) as usize]).is_none());
        assert!(Thumbnail::new(u32::MAX, u32::MAX, vec![]).is_none());
    }

    #[test]
    fn fit_scales_a_big_picture_down_and_keeps_its_colour() {
        let (w, h) = (1000u32, 500u32);
        let rgba: Vec<u8> = (0..w * h).flat_map(|_| [10u8, 120, 240, 255]).collect();
        let t = Thumbnail::fit(w, h, &rgba).unwrap();
        assert_eq!((t.width, t.height), (SIZE, SIZE / 2));
        assert_eq!(&t.rgba[..4], &[10, 120, 240, 255]);
        assert!(Thumbnail::fit(0, 5, &[]).is_none());
        assert!(Thumbnail::fit(2, 2, &[0; 3]).is_none());
        assert_eq!(Thumbnail::fit(2, 1, &[1; 8]).unwrap().rgba, vec![1; 8]);
    }

    #[test]
    fn large_pictures_are_bigger_and_only_a_few_are_kept() {
        let dir = scratch("large");
        let files: Vec<PathBuf> = (0..MAX_LARGE + 2)
            .map(|i| {
                let file = dir.join(format!("{i}.doc"));
                std::fs::write(&file, b"x").unwrap();
                file
            })
            .collect();
        let cache = dir.join("previews");
        let renderer: Renderer =
            Arc::new(|_: &Path| Thumbnail::fit_to(LARGE, 2000, 1000, &vec![9; 2000 * 1000 * 4]));
        let mut thumbs = Thumbs::large_in_dir(Some(cache.clone()), renderer);
        let ctx = Context::default();
        for file in &files {
            let size = wait_for(&mut thumbs, &ctx, file);
            assert_eq!(size, Vec2::new(LARGE as f32, LARGE as f32 / 2.0));
        }
        let kept = std::fs::read_dir(&cache).unwrap().count();
        assert!(kept <= MAX_LARGE, "{kept} files");
        assert!(thumbs.shown.len() <= 2);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn sized_pictures_keep_their_side_and_every_card() {
        let dir = scratch("sized");
        let file = dir.join("a.doc");
        std::fs::write(&file, b"x").unwrap();
        let renderer: Renderer =
            Arc::new(|_: &Path| Thumbnail::fit_to(480, 2000, 1000, &vec![9; 2000 * 1000 * 4]));
        let mut thumbs = Thumbs::sized_in_dir(Some(dir.join("thumbs-480")), 480, renderer);
        assert_eq!(
            wait_for(&mut thumbs, &Context::default(), &file),
            Vec2::new(480.0, 240.0)
        );
        assert_eq!(thumbs.limits.entries, MAX_ENTRIES);
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn wait_for(thumbs: &mut Thumbs, ctx: &Context, file: &Path) -> Vec2 {
        for _ in 0..500 {
            if let Some((_, size)) = thumbs.get(ctx, &file.display().to_string()) {
                return size;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        panic!("no picture of {}", file.display());
    }

    #[test]
    fn a_scaled_picture_has_more_pixels_in_the_same_places() {
        let ink = egui::Color32::from_rgb(200, 30, 40);
        let paper = egui::Color32::WHITE;
        let t = paint_scaled(100, 60, 2.0, LARGE, None, paper, |p, canvas| {
            assert_eq!(canvas.size(), Vec2::new(100.0, 60.0));
            let half = egui::Rect::from_min_size(canvas.min, Vec2::new(50.0, 60.0));
            p.rect_filled(half, 0.0, ink);
        })
        .unwrap();
        assert_eq!((t.width, t.height), (200, 120));
        let at = |x: usize, y: usize| t.rgba[(y * 200 + x) * 4..][..3].to_vec();
        assert_eq!(at(90, 110), vec![200, 30, 40]);
        assert_eq!(at(110, 110), vec![255, 255, 255]);
        assert!(paint_scaled(MAX_CANVAS, 1, 2.0, LARGE, None, paper, |_, _| {}).is_none());
    }

    #[test]
    fn fit_does_not_tint_with_transparent_pixels() {
        let (w, h) = (512u32, 2u32);
        let mut row = Vec::new();
        for x in 0..w {
            row.extend_from_slice(if x % 2 == 0 {
                &[255, 0, 0, 255]
            } else {
                &[0, 0, 0, 0]
            });
        }
        let rgba = [row.clone(), row].concat();
        let t = Thumbnail::fit(w, h, &rgba).unwrap();
        assert!(t.rgba[0] > 250 && t.rgba[1] < 5, "{:?}", &t.rgba[..4]);
        assert!((120..=135).contains(&t.rgba[3]));
    }

    #[test]
    fn prune_keeps_the_newest_within_both_limits() {
        let dir = scratch("prune");
        for i in 0..6u64 {
            let p = dir.join(format!("{i:016x}-0.thm"));
            std::fs::write(&p, vec![0u8; 100]).unwrap();
            let f = std::fs::File::options().write(true).open(&p).unwrap();
            f.set_modified(SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1000 + i))
                .unwrap();
        }
        assert_eq!(prune(&dir, 4, u64::MAX), 2);
        assert_eq!(prune(&dir, 100, 250), 2);
        let left: Vec<String> = entries(&dir)
            .iter()
            .map(|e| e.0.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        assert_eq!(left.len(), 2);
        assert!(left
            .iter()
            .all(|n| n.starts_with("0000000000000004") || n.starts_with("0000000000000005")));
        let _ = std::fs::remove_dir_all(&dir);
    }

    fn pump(thumbs: &mut Thumbs, ctx: &Context, path: &str) -> Option<(TextureId, Vec2)> {
        for _ in 0..500 {
            if let Some(t) = thumbs.get(ctx, path) {
                return Some(t);
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
            let idle = {
                let s = lock(&thumbs.shared);
                s.queue.is_empty() && !s.running
            };
            if idle {
                return thumbs.get(ctx, path);
            }
        }
        None
    }

    #[test]
    fn a_file_is_drawn_once_cached_and_drawn_again_when_it_changes() {
        let dir = scratch("flow");
        let files = scratch("flow-files");
        let file = files.join("a.doc");
        std::fs::write(&file, b"one").unwrap();
        let calls = Arc::new(AtomicUsize::new(0));
        let counter = Arc::clone(&calls);
        let renderer: Renderer = Arc::new(move |_| {
            counter.fetch_add(1, Ordering::SeqCst);
            Some(solid(8, 4, 90))
        });
        let ctx = Context::default();
        let path = file.to_str().unwrap();

        let mut thumbs = Thumbs::in_dir(Some(dir.clone()), Arc::clone(&renderer));
        let (_, size) = pump(&mut thumbs, &ctx, path).expect("a thumbnail");
        assert_eq!(size, Vec2::new(8.0, 4.0));
        assert_eq!(calls.load(Ordering::SeqCst), 1);
        assert_eq!(entries(&dir).len(), 1);

        // A new session finds it on disk: no second render.
        let mut again = Thumbs::in_dir(Some(dir.clone()), Arc::clone(&renderer));
        assert!(pump(&mut again, &ctx, path).is_some());
        assert_eq!(calls.load(Ordering::SeqCst), 1);

        // The file changed: drawn again, and the old version's file is gone.
        std::fs::write(&file, b"two, longer").unwrap();
        assert!(pump(&mut again, &ctx, path).is_some());
        assert_eq!(calls.load(Ordering::SeqCst), 2);
        assert_eq!(entries(&dir).len(), 1);

        // Off: nothing, and the memory is released; clearing empties the disk.
        again.set_enabled(false);
        assert!(again.get(&ctx, path).is_none());
        assert_eq!(again.textures(), 0);
        assert!(again.clear() > 0);
        assert_eq!(again.cache_bytes(), 0);
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::remove_dir_all(&files);
    }

    #[test]
    fn a_file_that_cannot_be_drawn_is_tried_once_a_session_and_a_panic_is_contained() {
        let dir = scratch("fail");
        let files = scratch("fail-files");
        let (none, boom) = (files.join("none.x"), files.join("boom.x"));
        std::fs::write(&none, b"x").unwrap();
        std::fs::write(&boom, b"y").unwrap();
        let calls = Arc::new(AtomicUsize::new(0));
        let counter = Arc::clone(&calls);
        let renderer: Renderer = Arc::new(move |p| {
            counter.fetch_add(1, Ordering::SeqCst);
            assert!(!p.ends_with("boom.x"), "a renderer bug");
            None
        });
        let ctx = Context::default();
        let mut thumbs = Thumbs::in_dir(Some(dir.clone()), Arc::clone(&renderer));
        assert!(pump(&mut thumbs, &ctx, none.to_str().unwrap()).is_none());
        assert!(pump(&mut thumbs, &ctx, boom.to_str().unwrap()).is_none());
        assert_eq!(calls.load(Ordering::SeqCst), 2);
        for path in [&none, &boom] {
            assert!(pump(&mut thumbs, &ctx, path.to_str().unwrap()).is_none());
        }
        assert_eq!(calls.load(Ordering::SeqCst), 2, "not again in this session");
        assert!(entries(&dir).is_empty(), "a failure is not kept on disk");
        // The next launch tries again: the app may draw them by then.
        let mut again = Thumbs::in_dir(Some(dir.clone()), renderer);
        assert!(pump(&mut again, &ctx, none.to_str().unwrap()).is_none());
        assert!(pump(&mut again, &ctx, boom.to_str().unwrap()).is_none());
        assert_eq!(calls.load(Ordering::SeqCst), 4);
        // A file that does not exist is never asked for.
        assert!(again
            .get(&ctx, files.join("gone.x").to_str().unwrap())
            .is_none());
        assert_eq!(calls.load(Ordering::SeqCst), 4);
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::remove_dir_all(&files);
    }

    /// Pluma 0.6.0 did not draw EPS and left that on disk; the version that does must try again.
    #[test]
    fn a_failure_kept_by_an_earlier_version_is_tried_again() {
        let dir = scratch("mark");
        let files = scratch("mark-files");
        let file = files.join("a.x");
        std::fs::write(&file, b"x").unwrap();
        let path = file.to_str().unwrap();
        let mark = dir.join(key_of(path).unwrap().file_name());
        std::fs::write(&mark, b"NTH1\0\0\0\0\0\0\0\0").unwrap();
        let mut thumbs = Thumbs::in_dir(Some(dir.clone()), Arc::new(|_| Some(solid(4, 4, 9))));
        assert!(pump(&mut thumbs, &Context::default(), path).is_some());
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::remove_dir_all(&files);
    }

    #[test]
    fn a_file_that_could_not_be_read_is_asked_for_again_later() {
        let files = scratch("later-files");
        let file = files.join("a.x");
        std::fs::write(&file, b"x").unwrap();
        let path = file.to_str().unwrap();
        let ctx = Context::default();
        let mut thumbs = Thumbs::in_dir(None, Arc::new(|_| Some(solid(4, 4, 9))));
        let key = key_of(path).unwrap();
        // The system said no.
        thumbs
            .shown
            .insert(key.clone(), Shown::Drawing { tries: 0 });
        lock(&thumbs.shared).done.push(Done {
            key: key.clone(),
            outcome: Outcome::Unreadable,
        });
        assert!(thumbs.get(&ctx, path).is_none());
        assert!(matches!(
            thumbs.shown.get(&key),
            Some(Shown::Waiting { tries: 1, .. })
        ));
        assert!(!lock(&thumbs.shared).running, "not before its time");
        // Its time comes, and now it can be read.
        let again = Instant::now();
        thumbs.shown.insert(key, Shown::Waiting { tries: 1, again });
        assert!(pump(&mut thumbs, &ctx, path).is_some());
        let _ = std::fs::remove_dir_all(&files);
    }

    #[test]
    fn a_folder_or_a_missing_file_is_not_readable_and_waits_stay_under_a_minute() {
        let files = scratch("readable");
        assert!(!readable(&files.join("gone")));
        assert!(!readable(&files));
        let empty = files.join("empty");
        std::fs::write(&empty, b"").unwrap();
        assert!(readable(&empty));
        assert_eq!(retry_after(1), Duration::from_secs(1));
        assert_eq!(retry_after(3), Duration::from_secs(4));
        assert_eq!(retry_after(u32::MAX), Duration::from_secs(60));
        let _ = std::fs::remove_dir_all(&files);
    }

    #[test]
    fn a_renderer_that_returns_too_much_is_scaled_down() {
        let dir = scratch("big");
        let files = scratch("big-files");
        let file = files.join("big.x");
        std::fs::write(&file, b"x").unwrap();
        let renderer: Renderer = Arc::new(|_| {
            // Built by hand on purpose: a renderer that skips `Thumbnail::new`.
            Some(Thumbnail {
                width: 1024,
                height: 512,
                rgba: vec![50; 1024 * 512 * 4],
            })
        });
        let ctx = Context::default();
        let mut thumbs = Thumbs::in_dir(Some(dir.clone()), renderer);
        let (_, size) = pump(&mut thumbs, &ctx, file.to_str().unwrap()).expect("a thumbnail");
        assert_eq!(size, Vec2::new(SIZE as f32, (SIZE / 2) as f32));
        let _ = std::fs::remove_dir_all(&dir);
        let _ = std::fs::remove_dir_all(&files);
    }

    fn pixel(t: &Thumbnail, x: u32, y: u32) -> [u8; 4] {
        let at = ((y * t.width + x) * 4) as usize;
        t.rgba[at..at + 4].try_into().unwrap()
    }

    #[test]
    fn paint_draws_shapes_where_they_are_and_blends_once_on_shared_edges() {
        use egui::{pos2, Color32, Rect};
        let t = paint(200, 100, None, Color32::WHITE, |p, canvas| {
            assert_eq!(canvas.size(), Vec2::new(200.0, 100.0));
            let half = Rect::from_min_max(pos2(20.0, 20.0), pos2(120.0, 80.0));
            p.rect_filled(half, 0.0, Color32::from_rgba_unmultiplied(0, 0, 0, 128));
            let clipped =
                p.with_clip_rect(Rect::from_min_max(pos2(150.0, 0.0), pos2(160.0, 100.0)));
            clipped.rect_filled(canvas, 0.0, Color32::RED);
        })
        .unwrap();
        assert_eq!((t.width, t.height), (200, 100));
        assert_eq!(pixel(&t, 5, 5), [255; 4]);
        assert_eq!(pixel(&t, 155, 50), [255, 0, 0, 255]);
        assert_eq!(pixel(&t, 165, 50), [255; 4]);
        // Every pixel inside the translucent box, its diagonal included, is the same grey.
        for y in 22..78 {
            for x in 22..118 {
                let [r, ..] = pixel(&t, x, y);
                assert!((125..=129).contains(&r), "{x},{y}: {r}");
            }
        }
    }

    #[test]
    fn paint_draws_text() {
        let t = paint(120, 40, None, egui::Color32::WHITE, |p, canvas| {
            p.text(
                canvas.center(),
                egui::Align2::CENTER_CENTER,
                "Nodalia",
                egui::FontId::proportional(24.0),
                egui::Color32::BLACK,
            );
        })
        .unwrap();
        let dark = t.rgba.chunks_exact(4).filter(|p| p[0] < 90).count();
        assert!((100..2000).contains(&dark), "{dark} dark pixels");
        assert_eq!(pixel(&t, 1, 1), [255; 4]);
    }

    #[test]
    fn paint_survives_hostile_sizes_and_coordinates() {
        use egui::{pos2, Color32, Rect, Stroke};
        assert!(paint(0, 10, None, Color32::WHITE, |_, _| {}).is_none());
        assert!(paint(MAX_CANVAS + 1, 10, None, Color32::WHITE, |_, _| {}).is_none());
        let t = paint(400, 300, None, Color32::WHITE, |p, _| {
            let far = Rect::from_min_max(pos2(-1e9, -1e9), pos2(1e9, 1e9));
            p.rect_filled(far, 0.0, Color32::BLUE);
            p.line_segment(
                [pos2(f32::NAN, 0.0), pos2(1.0, f32::INFINITY)],
                Stroke::new(1.0, Color32::RED),
            );
        })
        .unwrap();
        assert_eq!((t.width, t.height), (SIZE, 192));
    }

    #[test]
    fn cache_dir_refuses_names_that_escape() {
        assert!(cache_dir("").is_none());
        assert!(cache_dir("../x").is_none());
        assert!(cache_dir("a/b").is_none());
    }

    #[test]
    fn sizes_read_well() {
        assert_eq!(size_text(0), "0 B");
        assert_eq!(size_text(2048), "2 KB");
        assert_eq!(size_text(3 * 1024 * 1024 + 200_000), "3.2 MB");
    }
}
