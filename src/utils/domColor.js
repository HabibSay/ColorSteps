import { parseColor } from './color'

/**
 * Résout n'importe quelle couleur CSS (hex, rgb(), hsl(), nom CSS « red », etc.)
 * vers un hex canonique '#RRGGBB'. S'appuie sur le DOM du renderer pour les
 * formats que parseColor (pur) ne couvre pas (noms CSS, etc.).
 * Retourne null si la valeur n'est pas une couleur valide.
 */
export function cssColorToHex(input) {
  const direct = parseColor(input)
  if (direct) return direct
  if (typeof document === 'undefined' || !input) return null
  const probe = document.createElement('span')
  probe.style.color = ''
  probe.style.color = String(input).trim()
  if (!probe.style.color) return null
  document.body.appendChild(probe)
  const computed = getComputedStyle(probe).color
  document.body.removeChild(probe)
  return parseColor(computed)
}
