// Keep the server-rendered transcription readable with scripting disabled.
for (const el of document.querySelectorAll(
  'main p:not(.digest),blockquote,h2',
)) {
  const parts = el.textContent.split(/(⟦[^⟧]*⟧|\b[\w]+(?:_[\w]+)+\b)/)
  el.replaceChildren(
    ...parts.map((part, i) => {
      if (i % 2 === 0) return part
      if (part.startsWith('⟦')) {
        const math = document.createElement('span')
        try {
          katex.render(part.slice(1, -1), math, {
            output: 'mathml',
            trust: false,
            strict: 'ignore',
          })
          return math
        } catch {
          return part
        }
      }
      const code = document.createElement('code')
      code.textContent = part
      return code
    }),
  )
}
