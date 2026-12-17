;(() => {
  const rad = Math.PI / 180,
    cos = Math.cos,
    sin = Math.sin
  const at = (r, t) => [r * cos(t * rad), r * sin(t * rad)]
  const pt = (...args) =>
    args
      .flat()
      .map((n) => +n.toFixed(2))
      .join(' ')
  const line = (a, b) => 'M' + pt(a) + 'L' + pt(b)
  const stroke = (d, opacity = 0.5, w = 0.75, c = 'currentColor', extra = '') =>
    '<path d="' +
    d +
    '" fill="none" stroke="' +
    c +
    '" stroke-width="' +
    w +
    '" opacity="' +
    opacity +
    '" ' +
    extra +
    '/>'
  const dot = (x, y, r, col = 'currentColor', op = 1) =>
    '<circle cx="' +
    x +
    '" cy="' +
    y +
    '" r="' +
    r +
    '" opacity="' +
    op +
    '" fill="' +
    col +
    '"/>'
  const ring = (r, o = 0.4, w = 0.7, col = 'currentColor', extra = '') =>
    '<circle r="' +
    r +
    '" stroke-width="' +
    w +
    '" stroke="' +
    col +
    '" opacity="' +
    o +
    '" fill="none" ' +
    extra +
    '/>'
  const star = (x, y, r, col = 'currentColor') =>
    '<g transform="translate(' +
    pt(x, y) +
    ') scale(' +
    r / 10 +
    ')"><path fill="' +
    col +
    '" d="M0-13 Q.55-.86 10 0 Q.55.86 0 13 Q-.55.86-10 0 Q-.55-.86 0-13"/><path d="M-5-5 5 5 M5-5-5 5" fill="none" stroke="' +
    col +
    '" stroke-width=".68"/></g>'
  const gold = 'var(--foil)',
    paper = 'var(--bg)'
  let seed = 8637
  const rand = () => (seed = (seed * 16807) % 2147483647) / 2147483647
  let a =
    '<svg aria-hidden="true" viewBox="-265 -163 530 326" xmlns="http://www.w3.org/2000/svg"><defs><radialGradient id="warm"><stop stop-color="' +
    gold +
    '" stop-opacity=".25"/><stop stop-color="' +
    gold +
    '" stop-opacity="0" offset="1"/></radialGradient><radialGradient id="cool" cx=".76" cy=".78" r=".8"><stop stop-color="currentColor" stop-opacity=".075"/><stop stop-color="currentColor" stop-opacity="0" offset="1"/></radialGradient></defs>'
  for (let i = 0; i < 245; i++) {
    const x = (rand() - 0.5) * 500,
      y = (rand() - 0.5) * 278
    if (Math.hypot(x, y) < 117 || Math.abs(y) > 165 - Math.abs(x) * 0.27)
      continue
    a += dot(
      x,
      y,
      0.33 + rand() * 0.78,
      rand() > 0.6 ? gold : 'currentColor',
      rand() * 0.6 + 0.14,
    )
  }
  a += stroke(
    'M-231 0H232M0-152V152',
    0.32,
    0.65,
    'currentColor',
    'stroke-dasharray="4 4"',
  )
  a +=
    stroke('M-39 143L39-143', 0.65, 0.8) +
    dot(-39, 143, 1.8) +
    star(39, -143, 5, gold)
  a +=
    ring(132, 0.28, 0.64, 'currentColor', 'stroke-dasharray="1 4"') +
    ring(127, 0.54, 0.7) +
    ring(125, 0.22, 0.5)
  for (let i = 0; i < 240; i++) {
    const t = i * 1.5,
      major = i % 20 === 0,
      r = major ? 138 : i % 5 ? 124 : 121
    a += stroke(
      line(at(127, t), at(r, t)),
      major ? 0.85 : 0.46,
      major ? 0.88 : 0.64,
      major ? gold : 'currentColor',
    )
  }
  function globe(u, v) {
    const theta = u * rad,
      lat = v * rad,
      tilt = 0.32
    return [
      109 * cos(lat) * sin(theta),
      109 * (cos(tilt) * sin(lat) + sin(tilt) * cos(lat) * cos(theta)),
      cos(tilt) * cos(lat) * cos(theta) - sin(tilt) * sin(lat),
    ]
  }
  function curve(f, major) {
    let front = '',
      back = ''
    for (let i = 0; i < 144; i++) {
      const [x, y, z] = f(i),
        [X, Y] = f(i + 1)
      if (z >= 0) front += line([x, y], [X, Y])
      else back += line([x, y], [X, Y])
    }
    return (
      stroke(back, 0.105, 0.6) +
      stroke(front, major ? 0.7 : 0.39, major ? 1 : 0.64)
    )
  }
  a += '<g transform="rotate(15)">' + dot(0, 0, 109, 'url(#cool)')
  for (let i = -8; i < 9; i++)
    a += curve((t) => globe(t * 2.5, i * 10), i === 0)
  for (let i = 0; i < 24; i++)
    a += curve((t) => globe(i * 15, t * 1.25 - 90), false)
  a +=
    ring(109, 0.82, 0.9) +
    ring(111.5, 0.44, 0.65) +
    ring(106, 0.48, 0.55, 'currentColor', 'stroke-dasharray="1.2 1.6"') +
    '</g>'
  function orbit(rx, ry, angle, a0, a1, off = 0) {
    let d = ''
    for (let i = 0; i <= 148; i++) {
      const t = (a0 + ((a1 - a0) * i) / 148) * rad,
        x = (rx + off) * cos(t),
        y = (ry + off) * sin(t)
      d +=
        (i === 0 ? 'M' : 'L') +
        pt(
          x * cos(angle * rad) - y * sin(angle * rad),
          x * sin(angle * rad) + y * cos(angle * rad),
        )
    }
    return d
  }
  a +=
    stroke(
      orbit(193, 43, 18, 125, 235) + orbit(193, 43, 18, -55, 55),
      0.4,
      0.72,
    ) +
    stroke(
      orbit(193, 43, 18, 55, 125),
      0.5,
      0.64,
      'currentColor',
      'stroke-dasharray="2 3"',
    )
  a += stroke(
    orbit(222, 46, -21, 120, 240) + orbit(222, 46, -21, -60, 60),
    0.74,
    0.8,
    gold,
  )
  a +=
    stroke(orbit(222, 46, -21, 0, 180), 1, 5, paper) +
    stroke(orbit(222, 46, -21, 0, 180), 0.95, 1.2, gold)
  a += stroke(orbit(215, 38, -21, 0, 180), 0.78, 0.62, gold)
  a += '<g transform="rotate(-21)">'
  for (let i = 0; i < 165; i++) {
    const t = (i * Math.PI) / 164,
      w = i % 8 === 0 ? 7 : i % 4 === 0 ? 4 : 2
    a += stroke(
      line(
        [222 * cos(t), 46 * sin(t)],
        [(222 - w) * cos(t), (46 - w) * sin(t)],
      ),
      0.77,
      0.75,
      gold,
    )
  }
  a += '</g>'
  const stars = [
    [-193, 85, 7],
    [-151, -36, 5],
    [-76, 2, 7],
    [7, -56, 12],
    [67, -13, 9],
    [148, -79, 13],
    [192, 65, 5],
    [109, 98, 5],
    [-116, -94, 4],
    [-24, 81, 4],
  ]
  a += stroke('M-151-36L-76 2L7-56L67-13L148-79', 0.79, 0.86, gold)
  for (const [i, [x, y, r]] of stars.entries()) {
    a += dot(x, y, r * 2, 'url(#warm)') + dot(x, y, r * 0.53, paper)
    if (i === 3 || i === 5)
      a +=
        '<g transform="translate(' +
        pt(x, y) +
        ')">' +
        ring(17, 0.6, 0.65, gold) +
        ring(21, 0.5, 0.8, gold, 'stroke-dasharray="1 3"') +
        '</g>'
    a += star(x, y, r, i % 2 === 0 ? 'currentColor' : gold)
  }
  a +=
    dot(-186, -58, 3.4, gold) +
    dot(163, 74, 2.8, gold) +
    star(0, 0, 4) +
    dot(0, 0, 1.3, gold)
  a +=
    '<g font-family="Reader,serif" font-style="italic" font-size="13" fill="currentColor"><text x="-92" y="-7">β</text><text x="23" y="-72">α</text><text x="76" y="-2">γ</text></g>'
  document.getElementById('art').innerHTML = a + '</svg>'
})()
