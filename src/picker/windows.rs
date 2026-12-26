//! Pipette Win32 : une image figée de l'écran, une loupe, un clic.

use super::lens::{self, Area};
use crate::color::{Rgb, ink};
use anyhow::Context as _;
use futures::channel::oneshot;
use std::{cell::RefCell, thread};
use windows::{
    Win32::{
        Foundation::{COLORREF, HINSTANCE, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM},
        Graphics::Gdi::*,
        System::LibraryLoader::GetModuleHandleW,
        UI::{
            HiDpi::{
                DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, GetDpiForWindow,
                SetThreadDpiAwarenessContext,
            },
            Input::KeyboardAndMouse::{SetFocus, VK_ESCAPE},
            WindowsAndMessaging::*,
        },
    },
    core::{PCWSTR, w},
};

/// Pixels d'écran visibles de part et d'autre du pixel visé.
const REACH: i32 = 6;
/// Taille d'un pixel agrandi, à 96 ppp.
const ZOOM: i32 = 11;
const LABEL_HEIGHT: i32 = 30;
const CURSOR_GAP: i32 = 22;

pub async fn pick() -> anyhow::Result<Option<Rgb>> {
    let (sender, picked) = oneshot::channel();
    // La fenêtre a sa propre boucle de messages : l'interface reste fluide.
    thread::Builder::new()
        .name("pipette".into())
        .spawn(move || _ = sender.send(run()))?;
    Ok(picked.await.context("la pipette s'est interrompue")??)
}

/// Image 32 bits en mémoire, dessinable et lisible pixel par pixel.
struct Canvas {
    dc: HDC,
    bitmap: HBITMAP,
    previous: HGDIOBJ,
    pixels: *const u32,
    width: i32,
    height: i32,
}

impl Canvas {
    fn new(screen: HDC, width: i32, height: i32) -> windows::core::Result<Self> {
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: width,
                // Négatif : la première ligne en mémoire est celle du haut.
                biHeight: -height,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut pixels = std::ptr::null_mut();
        // SAFETY: `info` et `pixels` restent valides pendant les appels, et les
        // objets créés sont libérés dans `drop`.
        unsafe {
            let bitmap =
                CreateDIBSection(Some(screen), &info, DIB_RGB_COLORS, &mut pixels, None, 0)?;
            let dc = CreateCompatibleDC(Some(screen));
            let previous = SelectObject(dc, bitmap.into());
            Ok(Self {
                dc,
                bitmap,
                previous,
                pixels: pixels.cast(),
                width,
                height,
            })
        }
    }

    /// Couleur d'un pixel, ramené au bord s'il est hors de l'image.
    fn color(&self, x: i32, y: i32) -> Rgb {
        let x = x.clamp(0, self.width - 1);
        let y = y.clamp(0, self.height - 1);
        // SAFETY: l'indice est dans l'image, qui vit autant que `self`.
        let pixel = unsafe { *self.pixels.offset((y * self.width + x) as isize) };
        Rgb::from_u32(pixel & 0xFF_FFFF)
    }
}

impl Drop for Canvas {
    fn drop(&mut self) {
        // SAFETY: ces objets appartiennent à `self` et ne servent plus.
        unsafe {
            SelectObject(self.dc, self.previous);
            _ = DeleteObject(self.bitmap.into());
            _ = DeleteDC(self.dc);
        }
    }
}

struct Picker {
    /// Coin de l'écran virtuel, négatif si un écran est à gauche du principal.
    origin: (i32, i32),
    shot: Canvas,
    back: Canvas,
    cursor: (i32, i32),
    /// Cadre de la loupe actuellement affichée.
    lens: RECT,
    pressed: Option<Rgb>,
    picked: Option<Rgb>,
}

thread_local! {
    static PICKER: RefCell<Option<Picker>> = const { RefCell::new(None) };
}

/// Exécute `f` sur la pipette en cours. `None` si elle est fermée, ou déjà
/// empruntée par un message que Windows envoie pendant un autre.
fn with_picker<T>(f: impl FnOnce(&mut Picker) -> T) -> Option<T> {
    PICKER.with(|picker| picker.try_borrow_mut().ok()?.as_mut().map(f))
}

fn run() -> windows::core::Result<Option<Rgb>> {
    // SAFETY: appels Win32 avec des arguments valides, tous sur ce fil.
    unsafe {
        // Sans cela, les coordonnées seraient mises à l'échelle de l'affichage.
        SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let (left, top) = (
            GetSystemMetrics(SM_XVIRTUALSCREEN),
            GetSystemMetrics(SM_YVIRTUALSCREEN),
        );
        let (width, height) = (
            GetSystemMetrics(SM_CXVIRTUALSCREEN),
            GetSystemMetrics(SM_CYVIRTUALSCREEN),
        );

        let screen = GetDC(None);
        let canvases = Canvas::new(screen, width, height).and_then(|shot| {
            BitBlt(
                shot.dc,
                0,
                0,
                width,
                height,
                Some(screen),
                left,
                top,
                SRCCOPY | CAPTUREBLT,
            )?;
            Ok((shot, Canvas::new(screen, width, height)?))
        });
        ReleaseDC(None, screen);
        let (shot, back) = canvases?;

        let mut cursor = POINT::default();
        GetCursorPos(&mut cursor)?;
        PICKER.set(Some(Picker {
            origin: (left, top),
            shot,
            back,
            cursor: (cursor.x - left, cursor.y - top),
            lens: RECT::default(),
            pressed: None,
            picked: None,
        }));

        let outcome = show(left, top, width, height);
        let picker = PICKER.take();
        outcome.map(|()| picker.and_then(|picker| picker.picked))
    }
}

/// Ouvre la fenêtre et attend sa fermeture.
unsafe fn show(left: i32, top: i32, width: i32, height: i32) -> windows::core::Result<()> {
    const CLASS: PCWSTR = w!("ColorStepsPicker");
    // SAFETY: `on_message` a la signature attendue et vit autant que le programme.
    unsafe {
        let instance = HINSTANCE::from(GetModuleHandleW(None)?);
        // Un second enregistrement échoue sans conséquence : la classe existe.
        RegisterClassExW(&WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(on_message),
            hInstance: instance,
            hCursor: LoadCursorW(None, IDC_CROSS)?,
            lpszClassName: CLASS,
            ..Default::default()
        });
        let window = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
            CLASS,
            w!("Pipette ColorSteps"),
            WS_POPUP,
            left,
            top,
            width,
            height,
            None,
            None,
            Some(instance),
            None,
        )?;
        move_lens(window);
        _ = ShowWindow(window, SW_SHOW);
        _ = SetForegroundWindow(window);
        _ = SetFocus(Some(window));

        let mut message = MSG::default();
        while GetMessageW(&mut message, None, 0, 0).0 > 0 {
            DispatchMessageW(&message);
        }
        Ok(())
    }
}

extern "system" fn on_message(window: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    // SAFETY: `window` est la fenêtre qui reçoit le message, sur ce fil.
    unsafe {
        match message {
            WM_MOUSEMOVE => {
                with_picker(|picker| picker.cursor = position(l));
                move_lens(window);
            }
            // Le choix se fait au relâchement : fermer dès l'appui enverrait la
            // fin du clic à la fenêtre du dessous.
            WM_LBUTTONDOWN => {
                with_picker(|picker| {
                    picker.cursor = position(l);
                    picker.pressed = Some(picker.target());
                });
            }
            WM_LBUTTONUP => {
                let done = with_picker(|picker| {
                    picker.picked = picker.pressed;
                    picker.picked.is_some()
                });
                if done == Some(true) {
                    _ = DestroyWindow(window);
                }
            }
            WM_RBUTTONUP | WM_CLOSE => _ = DestroyWindow(window),
            WM_KEYDOWN if w.0 == usize::from(VK_ESCAPE.0) => _ = DestroyWindow(window),
            // Passer à une autre fenêtre, c'est renoncer.
            WM_KILLFOCUS => _ = PostMessageW(Some(window), WM_CLOSE, WPARAM(0), LPARAM(0)),
            WM_ERASEBKGND => return LRESULT(1),
            WM_PAINT => {
                let mut paint = PAINTSTRUCT::default();
                let dc = BeginPaint(window, &mut paint);
                let scale = GetDpiForWindow(window).max(96) as i32;
                with_picker(|picker| picker.paint(dc, paint.rcPaint, scale));
                _ = EndPaint(window, &paint);
            }
            WM_DESTROY => PostQuitMessage(0),
            _ => return DefWindowProcW(window, message, w, l),
        }
    }
    LRESULT(0)
}

/// Position du curseur transmise par un message de souris.
fn position(l: LPARAM) -> (i32, i32) {
    let low = l.0 as u32;
    (i32::from(low as u16 as i16), i32::from((low >> 16) as i16))
}

/// Recalcule le cadre de la loupe et redessine l'ancien et le nouveau.
unsafe fn move_lens(window: HWND) {
    // SAFETY: `window` est une fenêtre valide de ce fil.
    unsafe {
        let dpi = GetDpiForWindow(window).max(96) as i32;
        let frames = with_picker(|picker| {
            let before = picker.lens;
            picker.lens = picker.frame(dpi);
            [before, picker.lens]
        });
        for frame in frames.iter().flatten() {
            _ = InvalidateRect(Some(window), Some(frame), false);
        }
    }
}

fn scaled(value: i32, dpi: i32) -> i32 {
    value * dpi / 96
}

fn rgb(color: Rgb) -> COLORREF {
    COLORREF(u32::from_le_bytes([color.r, color.g, color.b, 0]))
}

impl Picker {
    fn target(&self) -> Rgb {
        self.shot.color(self.cursor.0, self.cursor.1)
    }

    /// Cadre de la loupe, sur l'écran où se trouve le curseur.
    unsafe fn frame(&self, dpi: i32) -> RECT {
        let side = (2 * REACH + 1) * scaled(ZOOM, dpi);
        let height = side + scaled(LABEL_HEIGHT, dpi);
        let mut info = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        let point = POINT {
            x: self.cursor.0 + self.origin.0,
            y: self.cursor.1 + self.origin.1,
        };
        // SAFETY: `info` a sa taille renseignée et vit pendant l'appel.
        unsafe {
            let monitor = MonitorFromPoint(point, MONITOR_DEFAULTTONEAREST);
            _ = GetMonitorInfoW(monitor, &mut info);
        }
        let screen = Area {
            left: info.rcMonitor.left - self.origin.0,
            top: info.rcMonitor.top - self.origin.1,
            right: info.rcMonitor.right - self.origin.0,
            bottom: info.rcMonitor.bottom - self.origin.1,
        };
        let gap = scaled(CURSOR_GAP, dpi);
        let (left, top) = lens::origin(self.cursor, (side, height), gap, screen);
        RECT {
            left,
            top,
            right: left + side,
            bottom: top + height,
        }
    }

    /// Compose hors écran, puis copie d'un bloc : pas de scintillement.
    unsafe fn paint(&self, dc: HDC, dirty: RECT, dpi: i32) {
        let back = self.back.dc;
        let (x, y) = (dirty.left, dirty.top);
        let (width, height) = (dirty.right - x, dirty.bottom - y);
        // SAFETY: les images et leurs contextes appartiennent à `self`.
        unsafe {
            _ = BitBlt(back, x, y, width, height, Some(self.shot.dc), x, y, SRCCOPY);
            self.paint_lens(back, dpi);
            _ = BitBlt(dc, x, y, width, height, Some(back), x, y, SRCCOPY);
        }
    }

    unsafe fn paint_lens(&self, dc: HDC, dpi: i32) {
        let color = self.target();
        let zoom = scaled(ZOOM, dpi);
        let line = scaled(1, dpi).max(1);
        let frame = self.lens;
        // SAFETY: chaque objet GDI créé ici est libéré avant de sortir.
        unsafe {
            for dy in -REACH..=REACH {
                for dx in -REACH..=REACH {
                    let (x, y) = (self.cursor.0 + dx, self.cursor.1 + dy);
                    let left = frame.left + (dx + REACH) * zoom;
                    let top = frame.top + (dy + REACH) * zoom;
                    let cell = RECT {
                        left,
                        top,
                        right: left + zoom,
                        bottom: top + zoom,
                    };
                    fill(dc, cell, self.shot.color(x, y));
                }
            }

            let label = RECT {
                top: frame.top + (2 * REACH + 1) * zoom,
                ..frame
            };
            fill(dc, label, color);

            // Le pixel visé est cerné de deux traits, visibles sur tout fond.
            let center = RECT {
                left: frame.left + REACH * zoom,
                top: frame.top + REACH * zoom,
                right: frame.left + (REACH + 1) * zoom,
                bottom: frame.top + (REACH + 1) * zoom,
            };
            outline(dc, grown(center, line), line, Rgb::WHITE);
            outline(dc, grown(center, 2 * line), line, Rgb::BLACK);
            outline(dc, frame, line, Rgb::BLACK);

            let font = CreateFontW(
                -scaled(15, dpi),
                0,
                0,
                0,
                FW_SEMIBOLD.0 as i32,
                0,
                0,
                0,
                DEFAULT_CHARSET,
                OUT_DEFAULT_PRECIS,
                CLIP_DEFAULT_PRECIS,
                CLEARTYPE_QUALITY,
                0,
                w!("Segoe UI"),
            );
            let previous = SelectObject(dc, font.into());
            SetBkMode(dc, TRANSPARENT);
            SetTextColor(dc, rgb(ink(color)));
            let mut text: Vec<u16> = color.hex().encode_utf16().collect();
            let mut place = label;
            DrawTextW(
                dc,
                &mut text,
                &mut place,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE,
            );
            SelectObject(dc, previous);
            _ = DeleteObject(font.into());
        }
    }
}

unsafe fn fill(dc: HDC, area: RECT, color: Rgb) {
    // SAFETY: le pinceau est libéré aussitôt après usage.
    unsafe {
        let brush = CreateSolidBrush(rgb(color));
        FillRect(dc, &area, brush);
        _ = DeleteObject(brush.into());
    }
}

/// Trace un cadre d'épaisseur `line` à l'intérieur de `area`.
unsafe fn outline(dc: HDC, area: RECT, line: i32, color: Rgb) {
    let sides = [
        RECT {
            bottom: area.top + line,
            ..area
        },
        RECT {
            top: area.bottom - line,
            ..area
        },
        RECT {
            right: area.left + line,
            ..area
        },
        RECT {
            left: area.right - line,
            ..area
        },
    ];
    for side in sides {
        // SAFETY: `dc` est valide pendant tout le dessin.
        unsafe { fill(dc, side, color) };
    }
}

fn grown(area: RECT, by: i32) -> RECT {
    RECT {
        left: area.left - by,
        top: area.top - by,
        right: area.right + by,
        bottom: area.bottom + by,
    }
}
