export function resolveShortcut(key) {
  switch (key) {
    case 'r': return 'random'
    case 'c': return 'copy'
    case 'ArrowRight': return 'next'
    case 'ArrowLeft': return 'prev'
    case 'Enter': return 'open'
    case 'Escape': return 'close'
    case '?': return 'help'
    default: return null
  }
}
