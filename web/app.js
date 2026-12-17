'use strict'
let site,
  total = 0,
  literalCount = 0,
  next = null,
  resultType = '',
  queryRequest,
  passageRequest,
  detail
const mode = document.querySelector('#mode')
const $ = (q) => document.querySelector(q)
const esc = (v) =>
  String(v ?? '').replace(
    /[&<>"']/g,
    (c) =>
      ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' })[
        c
      ],
  )
const icon = (n, cls = '') =>
  '<svg aria-hidden="true" class="icon ' +
  cls +
  '"><use href="#' +
  n +
  '"/></svg>'
const link = (url, name) =>
  '<a target="_blank" rel="noopener noreferrer" href="' +
  esc(url) +
  '">' +
  name +
  ' ' +
  icon('ext') +
  '</a>'
const dot = '<i class="dot" aria-hidden="true"></i>'
const preferenceKey = 'asterism.preferences'
function preferences() {
  try {
    const saved = JSON.parse(localStorage.getItem(preferenceKey)) || {}
    return Object.fromEntries(
      Object.entries(saved).filter(([, item]) => item.until > Date.now()),
    )
  } catch {
    return {}
  }
}
function remember(key, value) {
  try {
    localStorage.setItem(
      preferenceKey,
      JSON.stringify({
        ...preferences(),
        [key]: { value, until: Date.now() + 30 * 86400000 },
      }),
    )
  } catch {
    /* Storage may be disabled. The control still works in this tab. */
  }
}
const colorScheme = matchMedia('(prefers-color-scheme: dark)')
let zh = preferences().zh?.value ?? navigator.language.startsWith('zh'),
  dark = preferences().dark?.value ?? colorScheme.matches
colorScheme.addEventListener('change', (e) => {
  if (!preferences().dark) {
    dark = e.matches
    theme()
  }
})
const tr = (z, e) => (zh ? z : e)
const field = $('#query'),
  scope = $('#scope'),
  kind = $('#kind'),
  reader = $('#reader'),
  info = $('#info')
const type = (x) =>
  ({
    typeset: tr('段落定位', 'Paragraphs'),
    'pdf-extraction': tr('PDF 页码', 'PDF pages'),
    'abstract-only': tr('仅摘要', 'Abstract only'),
  })[x]
const date = (p) => p.date.replaceAll('-', '.')
const label = (el, s) => {
  el.setAttribute('aria-label', s)
  el.title = s
}
const clean = (s) => s.trim().replace(/\s+/g, ' ')
const withoutTex = (s) => s.replace(/[⟦⟧]/g, '')
let q = '',
  matches = [],
  selected = 0,
  pos = 0,
  pattern = null
const options = (el, arr) => {
  const value = el.value
  el.innerHTML = arr
    .map(([v, t]) => '<option value="' + v + '">' + t + '</option>')
    .join('')
  if (value) el.value = value
}
function theme() {
  document.documentElement.classList.toggle('dark', dark)
  $('#theme').innerHTML = icon(dark ? 'sun' : 'moon')
  label(
    $('#theme'),
    dark ? tr('浅色', 'Light theme') : tr('深色', 'Dark theme'),
  )
}
function language() {
  document.documentElement.lang = tr('zh-CN', 'en')
  document.title = 'Asterism ⁂ ' + site.name
  $('#about').textContent = tr('收录说明', 'Coverage')
  $('#lang').textContent = tr('EN', 'ZH')
  label($('#lang'), tr('English', 'Switch language'))
  $('#home').setAttribute('aria-label', tr('Asterism 首页', 'Asterism home'))
  $('h1').textContent =
    zh && site.zh ? site.zh : tr('研究文库', 'Research Library')
  $('#sub').textContent = site.name
  field.placeholder = tr(
    '检索题名、作者、DOI 或原文片段',
    'Search titles, authors, DOIs or passages',
  )
  field.setAttribute('aria-label', field.placeholder)
  $('#examples').hidden = !site.examples.length
  $('#examples').innerHTML =
    '<span>' +
    tr('试一试', 'Try') +
    '</span>' +
    site.examples
      .map(([cn, en]) => '<button>' + esc(tr(cn, en)) + '</button>')
      .join('')
  $('#local').textContent = site.name
  label($('#submit'), tr('检索', 'Search'))
  label($('#reset'), tr('清空', 'Clear'))
  label(scope, tr('检索范围', 'Search within'))
  label(kind, tr('收录形式', 'Coverage'))
  options(scope, [
    ['all', tr('全部字段', 'All fields')],
    ['title', tr('仅题名', 'Titles')],
    ['author', tr('仅作者', 'Authors')],
    ['body', tr('仅正文', 'Full text')],
    ['results', tr('研究成果', 'Results & contributions')],
  ])
  options(kind, [
    ['all', tr('全部文献', 'All records')],
    ['typeset', type('typeset')],
    ['pdf-extraction', type('pdf-extraction')],
    ['abstract-only', type('abstract-only')],
  ])
  label(mode, tr('匹配方式', 'Matching mode'))
  options(mode, [
    ['auto', tr('自动匹配', 'Automatic')],
    ['exact', tr('精确短语', 'Exact phrase')],
    ['related', tr('扩展检索', 'Related')],
  ])
  theme()
  if (queryRequest) {
    render()
    if (reader.open) drawPassage()
  }
}
function makePattern(s) {
  if (!s) return null
  const t = s.replace(/[.*+?^$()|[\]\\]/g, '\\$&').replace(/ /g, '\\s+')
  return new RegExp(
    /^[A-Za-z0-9_]+$/.test(s) && s.includes('_')
      ? '(?<![a-z0-9_])' + t + '(?![a-z0-9_])'
      : t,
    'iu',
  )
}
function highlight(s) {
  if (!pattern) return esc(s)
  let out = '',
    i = 0
  for (const m of s.matchAll(new RegExp(pattern.source, 'giu'))) {
    out += esc(s.slice(i, m.index)) + '<mark>' + esc(m[0]) + '</mark>'
    i = m.index + m[0].length
  }
  return out + esc(s.slice(i))
}

function showMath(s) {
  return s
    .split(/(⟦[^⟧]*⟧)/)
    .map((part, i) => {
        if (i % 2 === 0)
        return part
          .split(/(\b[\w]+(?:_[\w]+)+\b)/)
          .map((x, j) =>
            j % 2 ? '<code>' + highlight(x) + '</code>' : highlight(x),
          )
          .join('')
      const tex = part.slice(1, -1)
      if (pattern?.test(tex)) return highlight(tex)
      try {
        return (
          '<span class="eq">' +
          katex.renderToString(tex, {
            output: 'mathml',
            throwOnError: true,
            strict: 'ignore',
            trust: false,
          }) +
          '</span>'
        )
      } catch {
        return esc(tex)
      }
    })
    .join('')
}

const tag = (p) =>
  '<span class="tag">' +
  icon(p.textSource === 'typeset' ? 'book' : 'file') +
  type(p.textSource) +
  '</span>'
const titles = (p, level) =>
  '<' +
  level +
  ' class="title"' +
  (level === 'h2' ? ' id="rtitle"' : '') +
  '>' +
  highlight(zh && p.zh ? p.zh : p.title) +
  '</' +
  level +
  '>' +
  (zh && p.zh
    ? '<span class="subtitle" lang="en">' + highlight(p.title) + '</span>'
    : '')
const meta = (p) =>
  '<span class="meta"><span>' +
  highlight(p.authors.join(', ')) +
  '</span>' +
  (p.doi ? dot + '<span>' + highlight(p.doi) + '</span>' : '') +
  '</span>'

const where = (b) =>
  [
    b.kind === 'editorial' ? tr('成果索引', 'Editorial index') : '',
    b.page ? tr('第 ' + b.page + ' 页', 'Page ' + b.page) : '',
    b.kind === 'reference'
      ? tr('参考文献', 'References')
      : b.kind === 'contents'
        ? tr('目录', 'Contents')
        : b.kind === 'abstract'
          ? tr('摘要', 'Abstract')
          : withoutTex(b.section),
  ]
    .filter(Boolean)
    .join(' · ')
function row({ work: p, early_version, hits, preview, matched }, i) {
  let sub = ''
  const old = p.versions[early_version]
  if (old)
    sub =
      '<span class="loc">' +
      tr('匹配早期版本', 'Earlier version') +
      ' · v' +
      esc(old.version) +
      '</span><span class="snip">' +
      highlight(old.title) +
      '</span>'
  if (preview) {
    const related = matched === 'related' ? tr('相关线索 · ', 'Related · ') : ''
    sub +=
      '<span class="loc">' +
      related +
      highlight(where(preview) || type(p.textSource)) +
      (hits.length > 1
        ? ' &nbsp; · &nbsp; ' + hits.length + tr(' 处', ' passages')
        : '') +
      '</span><span class="snip" lang="en">' +
      highlight(withoutTex(preview.excerpt)) +
      '</span>'
  } else if (matched === 'keyword')
    sub += '<span class="loc">' + highlight(p.keywords.join(' · ')) + '</span>'
  else if (matched === 'related-title')
    sub += '<span class="loc">' + tr('相关题名', 'Related title') + '</span>'
  return (
    '<button class="row" data-i="' +
    i +
    '"><span class="number">' +
    String(i + 1).padStart(2, '0') +
    '</span><span class="main">' +
    titles(p, 'span') +
    meta(p) +
    sub +
    '</span><span class="date">' +
    esc(date(p)) +
    tag(p) +
    '</span>' +
    icon('arr', 'arrow') +
    '</button>'
  )
}

function render() {
  const source = {
    literal: tr('文字匹配', 'Text match'),
    lexical: tr('相关线索 · 词项', 'Related · lexical'),
    hybrid: tr('相关线索 · 混合检索', 'Related · hybrid'),
    'lexical-fallback': tr(
      '语义服务不可用 · 词项检索',
      'Semantic search unavailable · lexical',
    ),
  }[resultType]
  const prefix =
    total > 0 && literalCount === 0 && q
      ? tr('没有直接匹配 · ', 'No direct match · ') + source
      : source
  $('#heading').innerHTML =
    (q ? tr('检索结果', 'Results') : tr('文献目录', 'Catalogue')) +
    '<small>' +
    total +
    '</small>'
  $('#summary').innerHTML =
    q || kind.value !== 'all' || scope.value !== 'all' || mode.value !== 'auto'
      ? '<span>' +
        (q ? prefix + ' &nbsp; “' + esc(q) + '”' : tr('已筛选', 'Filtered')) +
        '</span><button id="back">' +
        tr('返回全部', 'View all') +
        icon('close') +
        '</button>'
      : ''
  $('#list').innerHTML = total
    ? matches.map(row).join('')
    : '<div class="empty"><h3>' +
      tr('没有找到匹配的文献', 'No matching records') +
      '</h3><p>' +
      tr(
        '可以缩短短语，或换用论文中的英文术语。',
        'Try a shorter phrase or a term from the original paper.',
      ) +
      '</p><button id="again">' +
      tr('重新检索', 'Edit search') +
      icon('arr') +
      '</button></div>'
  $('#more').innerHTML =
    next !== null
      ? '<button>' + tr('显示更多', 'Show more') + icon('down') + '</button>'
      : ''
  if (reader.open) markSelection()
}
async function get(url, signal) {
  const res = await fetch(url, {
    signal,
    headers: { Accept: 'application/json' },
  })
  if (!res.ok) throw Error(res.status)
  return res.json()
}
function parameters() {
  const params = new URLSearchParams()
  if (clean(field.value)) params.set('q', clean(field.value))
  for (const el of [scope, kind, mode])
    if (el.selectedIndex > 0) params.set(el.id, el.value)
  return params
}
function restore() {
  const params = new URLSearchParams(location.search)
  field.value = params.get('q') || ''
  for (const el of [scope, kind, mode]) {
    el.value = params.get(el.id)
    if (el.selectedIndex < 0) el.selectedIndex = 0
  }
  search(false, false)
}
let submitted
async function search(more = false, writeURL = true) {
  if (!more) {
    if (reader.open) hideReader()
    passageRequest?.abort()
    submitted = parameters()
    if (writeURL && location.search.slice(1) !== submitted.toString())
      history.pushState(null, '', submitted.size ? '/?' + submitted : '/')
  }
  const params = new URLSearchParams(submitted)
  if (more) params.set('offset', next)
  queryRequest?.abort()
  const controller = (queryRequest = new AbortController())
  $('#reset').hidden = !field.value
  $('#notice').textContent = ''
  $('#list').setAttribute('aria-busy', 'true')
  $('#list').inert = true
  try {
    const data = await get('/api/search?' + params, controller.signal)
    if (controller.signal.aborted) return false
    if (site.generation !== data.generation) {
      if (more) {
        location.reload()
        return false
      }
      site = await get('/api/info', controller.signal)
      language()
    }
    q = data.query
    pattern = makePattern(q)
    matches = more ? matches.concat(data.items) : data.items
    total = data.total
    literalCount = data.literal_count
    next = data.next
    resultType = data.retrieval
    document.body.classList.toggle('searching', !!q)
    render()
    return true
  } catch (error) {
    if (!controller.signal.aborted)
      $('#notice').textContent = tr(
        '未能更新结果，请重试。',
        'Could not refresh results. Please retry.',
      )
    return false
  } finally {
    if (!controller.signal.aborted) {
      $('#list').inert = false
      $('#list').removeAttribute('aria-busy')
    }
  }
}
function submit() {
  field.value = clean(field.value)
  search()
  window.scrollTo({ top: 0, behavior: 'instant' })
}
function reset() {
  field.value = ''
  kind.value = scope.value = 'all'
  mode.value = 'auto'
  submit()
}
function pair(index, n, action) {
  return (
    '<span class="pair"><button data-action="' +
    action +
    'prev" aria-label="' +
    tr('上一项', 'Previous') +
    '" ' +
    (!index ? 'disabled' : '') +
    '>' +
    icon('arr', 'rev') +
    '</button><span>' +
    (index + 1) +
    ' / ' +
    n +
    '</span><button data-action="' +
    action +
    'next" aria-label="' +
    tr('下一项', 'Next') +
    '" ' +
    (index + 1 >= n ? 'disabled' : '') +
    '>' +
    icon('arr') +
    '</button></span>'
  )
}
const close =
  '<button data-action="close"><svg class="icon"><use href="#close"/></svg></button>'
const desktop = matchMedia('(min-width: 1001px)')
function markSelection() {
  $('#list [aria-current]')?.removeAttribute('aria-current')
  const row = $('[data-i="' + selected + '"]')
  row.setAttribute('aria-current', 'true')
  if (desktop.matches)
    row.scrollIntoView({ block: 'nearest', behavior: 'instant' })
}
function hideReader() {
  passageRequest?.abort()
  reader.close()
  document.body.classList.remove('split')
  const row = $('#list [aria-current]')
  if (!row) return
  row.removeAttribute('aria-current')
  row.focus({ preventScroll: true })
  row.scrollIntoView({ block: 'nearest', behavior: 'instant' })
}
desktop.addEventListener('change', () => {
  if (!reader.open || info.open) return
  reader.close()
  drawPassage()
})
reader.addEventListener('cancel', (e) => {
  e.preventDefault()
  hideReader()
})

async function show(index = selected, position = pos) {
  if (index < 0 || index >= total) return
  passageRequest?.abort()
  const controller = (passageRequest = new AbortController())
  reader.setAttribute('aria-busy', 'true')
  try {
    if (index >= matches.length && !(await search(true))) return
    if (controller.signal.aborted) return
    const item = matches[index]
    const p = item.work
    const id =
      item.hits[position] ||
      (p.abstract
        ? item.revision + '-0'
        : p.textSource !== 'abstract-only'
          ? item.revision + '-1'
          : null)
    const passage = id
      ? await get('/api/passages/' + id, controller.signal)
      : null
    if (controller.signal.aborted) return
    selected = index
    pos = position
    const version = p.versions.length ? 'v' + p.versions[0].version : ''
    const b = passage?.block
    const src = passage?.url || p.url
    const permalink = id ? new URL('/cite/' + id, location.origin).href : null
    const citation =
      [
        p.authors.join(', '),
        p.title,
        p.date,
        version,
        p.doi && 'https://doi.org/' + p.doi,
        b && where(b),
      ]
        .filter(Boolean)
        .join('. ') +
      '\n' +
      src +
      (b?.evidence ? '\n' + b.evidence : '') +
      (permalink ? '\n' + permalink : '')
    detail = {
      p,
      b,
      version,
      src,
      permalink,
      citation,
      data: passage || p,
      hits: item.hits,
      old: p.versions[item.early_version],
      related: item.matched.startsWith('related'),
    }
    drawPassage()
  } catch (error) {
    if (!controller.signal.aborted)
      panel(
        tr('无法核对原文', 'Passage unavailable'),
        '<p>' +
          tr(
            '未能读取这个版本的内容，请重新检索。',
            'This revision could not be read. Please refresh the results.',
          ) +
          '</p>',
      )
  } finally {
    if (!controller.signal.aborted) reader.removeAttribute('aria-busy')
  }
}
function drawPassage() {
  const { p, hits, old, b, src, version, data, permalink, related } = detail
  let body = ''
  if (b) {
    const context = (other) =>
      other ? '<p class="context">' + showMath(other.text) + '</p>' : ''
    const header = b.kind === 'editorial'
      ? tr('研究社整理 · 研究成果', 'Editorial result · Astrmira')
      : related
      ? tr('相关线索', 'Related passage')
      : b.kind === 'reference'
        ? tr('参考文献', 'Bibliography')
        : b.page
          ? tr('PDF 提取文本', 'Extracted PDF')
          : b.kind === 'abstract'
            ? tr('摘要', 'Abstract')
            : tr('原文上下文', 'In context')
    body =
      '<div class="overline">' +
      header +
      (b.page ? ' · ' + tr('第 ' + b.page + ' 页', 'Page ' + b.page) : '') +
      '</div>' +
      '<div class="between"><h3 lang="en">' +
      highlight(withoutTex(b.section)) +
      '</h3>' +
      (hits.length > 1 ? pair(pos, hits.length, 'hit') : '') +
      '</div>' +
      '<div class="extract" lang="en">' +
      context(data.before) +
      '<p class="' +
      (b.kind === 'abstract' && !hits.length ? '' : 'focused') +
      '">' +
      showMath(b.text) +
      '</p>' +
      context(data.after) +
      '</div>'
  }
  const attrib =
    b?.kind === 'editorial'
      ? tr('研究社整理。核对', 'Editorial summary. Check the ') +
        link(b.evidence, tr('论文原页', 'original PDF page'))
      : p.textSource === 'abstract-only'
      ? tr(
          '仅收录书目信息与摘要。',
          'Only metadata and the abstract are available.',
        )
      : tr(
          '文本排版与公式可能有差异，请核对',
          'Spacing and math formatting may differ. Check the ',
        ) + link(src, tr('原文', 'source'))
  const license =
    p.license === 'cc-by-4.0'
      ? link('https://creativecommons.org/licenses/by/4.0/', 'CC BY 4.0')
      : esc(p.license)
  const history = old
    ? '<p class="note">' +
      tr('匹配的是早期版本', 'Earlier version matched') +
      ' ' +
      link(old.url, 'v' + esc(old.version) + ' · ' + highlight(old.title)) +
      '<br>' +
      tr(
        '下方内容和引用对应当前收录版本。',
        'The text and citation below refer to the current record.',
      ) +
      '</p>'
    : ''
  const versions =
    p.versions.length > 1
      ? '<details><summary>' +
        tr('版本记录', 'Versions') +
        ' · ' +
        p.versions.length +
        '</summary><ul>' +
        p.versions
          .map(
            (v) =>
              '<li>' +
              link(
                v.url,
                'v' +
                  esc(v.version) +
                  ' · ' +
                  esc(v.date) +
                  ' &nbsp; ' +
                  highlight(v.title),
              ) +
              '</li>',
          )
          .join('') +
        '</ul></details>'
      : ''
  reader.innerHTML =
    '<div class="bar"><button data-action="close">' +
    icon('arr', 'rev') +
    (q
      ? tr('返回结果', 'Back to results')
      : tr('返回目录', 'Back to catalogue')) +
    '</button>' +
    pair(selected, total, 'paper') +
    '</div>' +
    '<div class="pad"><div class="overline">' +
    [type(p.textSource), esc(version), esc(date(p))]
      .filter(Boolean)
      .join(' &nbsp; · &nbsp; ') +
    '</div>' +
    titles(p, 'h2') +
    meta(p) +
    history +
    '<div class="actions">' +
    link(
      p.textSource === 'abstract-only' && b?.kind !== 'editorial' ? p.sourceUrl || p.url : src,
      b?.kind === 'editorial' ? tr('定位成果', 'View result') : b && b.kind !== 'abstract'
        ? tr('定位原文', 'View passage')
        : tr('查看原文', 'Read source'),
    ) +
    (b?.evidence ? link(b.evidence, 'PDF · ' + b.page) :
      p.pdf && p.textSource !== 'abstract-only' ? link(p.pdf, 'PDF') : '') +
    '<button data-action="cite">' +
    icon('copy') +
    tr('复制引用', 'Copy citation') +
    '</button><button data-action="data">' +
    tr('来源数据', 'Source data') +
    '</button></div>' +
    (permalink
      ? '<div class="permanent">' +
        link(permalink, tr('此版本的固定链接', 'Permanent link')) +
        '</div>'
      : '') +
    body +
    '<div class="note">' +
    attrib +
    (license ? ' · ' + (b?.evidence ? tr('论文许可 ', 'Paper license ') : '') + license : '') +
    '</div>' +
    versions +
    '<details><summary>' +
    tr('关键词与出处', 'Keywords & source') +
    '</summary><p class="note">' +
    highlight(p.keywords.join(' · ')) +
    '<br>' +
    link(p.sourceUrl || p.url, esc(p.doi || tr('文献来源', 'Source'))) +
    '</p></details></div>'
  if (!reader.open) {
    document.body.classList.add('split')
    if (desktop.matches) reader.show()
    else reader.showModal()
  }
  markSelection()
  reader.scrollTop = 0
  if (b)
    requestAnimationFrame(() => {
      const focus =
        reader.querySelector('.focused mark') ||
        reader.querySelector('.focused')
      if (!focus) return
      const y = focus.getBoundingClientRect().top
      if (y > reader.clientHeight * 0.73)
        reader.scrollTop += y - Math.max(150, reader.clientHeight * 0.45)
    })
}
function panel(title, content) {
  info.innerHTML =
    '<div class="bar"><span>Asterism &nbsp; ⁂</span>' +
    close +
    '</div><div class="pad"><h2 id="ititle">' +
    title +
    '</h2>' +
    content +
    '</div>'
  label(info.querySelector('button'), tr('关闭', 'Close'))
  info.showModal()
  info.scrollTop = 0
}

function about() {
  const licenses = ['inter', 'newsreader', 'noto', 'katex']
    .map((x) => link('/assets/' + x + '-LICENSE.txt', x))
    .join(' ')
  panel(
    tr('收录说明', 'Collection coverage'),
    '<p>' +
      esc(site.name) +
      ' · ' +
      site.works +
      tr(' 篇文献', ' records') +
      '</p><ul>' +
      '<li>' +
      site.typeset +
      tr(
        ' 篇排版正文，可核对段落或章节。',
        ' typeset texts, with passage or section links where available.',
      ) +
      '</li>' +
      '<li>' +
      site.pdf +
      tr(' 篇 PDF 提取文本，按页核对。', ' PDF extractions with page links.') +
      '</li>' +
      '<li>' +
      site.abstracts +
      tr(
        ' 篇仅含书目信息或摘要。',
        ' records with metadata or abstract only.',
      ) +
      '</li></ul>' +
      '<h3>' +
      tr('检索与核查', 'Retrieval and sources') +
      '</h3>' +
      '<p>' +
      tr(
        '自动匹配优先查找原句、题名和标识符。加双引号可只查原句。扩展检索会列出相关线索，引用前请核对原文。',
        'Automatic mode looks for matching text, titles and identifiers first. Quote a phrase to require it. Related results are leads to check against the original.',
      ) +
      '</p>' +
      '<p>' +
      tr(
        '固定链接指向导入时保存的文本。旧题名可用于检索，各版内容请查看对应的出处。公式、断行与跨页短语可能漏检。',
        'Permanent links refer to the archived text. Earlier titles link to their original records. Math, line breaks and page breaks may affect matching.',
      ) +
      '</p>' +
      '<p>' +
      (site.semantic
        ? tr(
            '扩展检索可能会将查询发送到本站配置的向量服务。',
            'Related search may send your query to the configured embedding provider.',
          )
        : tr(
            '当前使用本地词项检索。',
            'This collection is using local lexical search.',
          )) +
      '</p>' +
      '<details><summary>' +
      tr('字体与排版软件许可', 'Font and typesetting licenses') +
      '</summary><p class="note">' +
      licenses +
      '</p></details>',
  )
}
async function copy(btn, s) {
  try {
    await navigator.clipboard.writeText(s)
    const html = btn.innerHTML
    btn.textContent = tr('已复制', 'Copied')
    setTimeout(() => (btn.innerHTML = html), 1500)
  } catch {
    if (!info.open) panel(tr('引用', 'Citation'), '<pre>' + esc(s) + '</pre>')
    const r = document.createRange()
    r.selectNodeContents(info.querySelector('pre'))
    getSelection().removeAllRanges()
    getSelection().addRange(r)
  }
}
reader.addEventListener('click', (e) => {
  const btn = e.target.closest('[data-action]')
  if (!btn) return
  const action = btn.dataset.action
  if (action === 'close') return hideReader()
  if (action === 'cite') return copy(btn, detail.citation)
  if (action === 'data')
    return panel(
      tr('来源数据', 'Source data'),
      '<p class="note">' +
        tr(
          '来源指纹对应导入文件，版本指纹对应这份书目和整理后的正文。',
          'The source digest identifies the imported file. The revision digest identifies the record and its transcription.',
        ) +
        '</p><button data-action="json">' +
        icon('copy') +
        tr('复制 JSON', 'Copy JSON') +
        '</button><pre>' +
        esc(JSON.stringify(detail.data, null, 2)) +
        '</pre>',
    )
  const d = action.endsWith('next') ? 1 : -1
  if (action.startsWith('paper')) show(selected + d, 0)
  else show(selected, pos + d)
})
info.addEventListener('click', (e) => {
  const btn = e.target.closest('[data-action]')
  if (btn?.dataset.action === 'json')
    copy(btn, info.querySelector('pre').textContent)
  else if (btn) info.close()
})
for (const d of [reader, info])
  d.addEventListener('click', (e) => {
    if (e.target !== d) return
    const r = d.getBoundingClientRect()
    if (
      e.clientX < r.left ||
      e.clientX > r.right ||
      e.clientY < r.top ||
      e.clientY > r.bottom
    )
      d === reader ? hideReader() : d.close()
  })
$('#list').onclick = (e) => {
  const item = e.target.closest('[data-i]')
  if (item) {
    show(+item.dataset.i, 0)
  } else if (e.target.closest('#again')) {
    field.focus()
    field.select()
  }
}
$('#examples').onclick = (e) => {
  if (e.target.matches('button')) {
    field.value = e.target.textContent
    submit()
  }
}
$('form').onsubmit = (e) => {
  e.preventDefault()
  submit()
}
$('#more').onclick = async (e) => {
  if (e.target.closest('button')) {
    const first = matches.length
    if (await search(true))
      $('#list').children[first]?.focus({ preventScroll: true })
  }
}
$('#summary').onclick = (e) => {
  if (e.target.closest('button')) reset()
}
$('#about').onclick = about
$('#theme').onclick = () => {
  dark = !dark
  remember('dark', dark)
  theme()
}
$('#lang').onclick = () => {
  zh = !zh
  remember('zh', zh)
  language()
}
$('#home').onclick = reset
$('#reset').onclick = () => {
  field.value = ''
  submit()
  field.focus()
}
field.oninput = () => {
  $('#reset').hidden = !field.value
  if (!field.value) search()
}
mode.onchange = scope.onchange = kind.onchange = () => search()
document.addEventListener('keydown', (e) => {
  if (e.key === 'Escape' && reader.open && !info.open && desktop.matches) {
    e.preventDefault()
    hideReader()
    return
  }
  if (
    reader.open ||
    info.open ||
    e.isComposing ||
    e.ctrlKey ||
    e.altKey ||
    e.metaKey
  )
    return
  if (e.key === '/' && document.activeElement !== field) {
    e.preventDefault()
    field.focus()
    field.select()
  } else if (e.key === 'Escape') {
    if (field.value || q) reset()
    else field.blur()
  }
})
window.addEventListener('popstate', restore)
async function init() {
  theme()
  try {
    site = await get('/api/info')
    language()
    restore()
  } catch {
    $('#notice').textContent = tr(
      '文库暂时无法访问，请刷新。',
      'Unable to open the collection. Please reload.',
    )
  }
}
init()
