/** Rendu canvas du dégradé et téléchargement PNG (renderer / DOM). */
export function exportPng(colors, width = 1200, height = 630, filename = 'colorsteps-gradient.png') {
  if (!colors || !colors.length) return
  const canvas = document.createElement('canvas')
  canvas.width = width
  canvas.height = height
  const ctx = canvas.getContext('2d')
  const w = width / colors.length
  colors.forEach((c, i) => {
    ctx.fillStyle = `rgb(${c[0]}, ${c[1]}, ${c[2]})`
    ctx.fillRect(Math.floor(i * w), 0, Math.ceil(w) + 1, height)
  })
  canvas.toBlob((blob) => {
    if (!blob) return
    const url = URL.createObjectURL(blob)
    const a = document.createElement('a')
    a.href = url
    a.download = filename
    document.body.appendChild(a)
    a.click()
    a.remove()
    URL.revokeObjectURL(url)
  }, 'image/png')
}
