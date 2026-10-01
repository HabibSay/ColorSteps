/** Disponibilité de l'API EyeDropper (Chromium/Electron). */
export function isEyeDropperSupported() {
  return typeof window !== 'undefined' && 'EyeDropper' in window
}

/** Ouvre la pipette système et renvoie '#rrggbb', ou null (annulé / indispo). */
export async function pickColor() {
  if (!isEyeDropperSupported()) return null
  try {
    const result = await new window.EyeDropper().open()
    return result && result.sRGBHex ? result.sRGBHex : null
  } catch {
    return null
  }
}
