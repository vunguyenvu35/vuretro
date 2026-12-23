-- Pandoc Lua filter for the baseline export (runs before scripts/docs-reference/refdoc.lua).
-- Reads the manifest written by export.py (metadata vr-manifest) and:
--   * sets the cover / TOC metadata that refdoc.lua uses;
--   * turns the front matter of each source into a small metadata table;
--   * drops the document's first level-1 heading (it is the cover title) for single documents;
--   * replaces every image by its prepared PNG(s) with an explicit size, a numbered caption
--     (the SVG title, else the alt text) and the alt text kept as the picture's description; landscape figures are wrapped in
--     markers that post.py turns into section breaks; an image not in the manifest is an error;
--   * rewrites relative links: to an exported document -> link to its .docx (or an anchor in
--     the same file); to any other repo file -> plain text with the repo path;
--   * shows raw HTML-looking text such as <n> literally, as GitHub does in these docs.
local utils = pandoc.utils
local M

local function read(path)
  local f = assert(io.open(path, 'r'))
  local s = f:read('a')
  f:close()
  return s
end

local function norm(p)
  local out = {}
  for seg in p:gmatch('[^/]+') do
    if seg == '..' then
      if #out > 0 and out[#out] ~= '..' then table.remove(out) else table.insert(out, '..') end
    elseif seg ~= '.' then
      table.insert(out, seg)
    end
  end
  return table.concat(out, '/')
end

local function dirname(p)
  return p:match('^(.*)/[^/]*$') or ''
end

local function relpath(from_dir, to)
  local a, b = {}, {}
  for s in from_dir:gmatch('[^/]+') do table.insert(a, s) end
  for s in to:gmatch('[^/]+') do table.insert(b, s) end
  local i = 1
  while i <= #a and i <= #b and a[i] == b[i] do i = i + 1 end
  local parts = {}
  for _ = i, #a do table.insert(parts, '..') end
  for j = i, #b do table.insert(parts, b[j]) end
  return table.concat(parts, '/')
end

local function urldecode(s)
  return (s:gsub('%%(%x%x)', function(h) return string.char(tonumber(h, 16)) end))
end

local function words(s)
  local out = pandoc.List()
  local first = true
  -- ASCII whitespace only: %S would split UTF-8 letters whose bytes include 0xA0 (à)
  for w in tostring(s):gmatch('[^ \t\r\n]+') do
    if not first then out:insert(pandoc.Space()) end
    out:insert(pandoc.Str(w))
    first = false
  end
  return out
end

local function meta_table(meta)
  local rows = {}
  for _, kv in ipairs(meta) do
    table.insert(rows, { { pandoc.Plain(words(kv[1])) }, { pandoc.Plain(words(kv[2])) } })
  end
  local st = pandoc.SimpleTable({}, { pandoc.AlignDefault, pandoc.AlignDefault }, { 0, 0 },
    { { pandoc.Plain(words('Front matter')) }, { pandoc.Plain(words('Value')) } }, rows)
  return utils.from_simple_table(st)
end

-- ------------------------------------------------------------------ links
local function link_target(target)
  if target:match('^[%a][%w+.-]*:') or target:match('^#') then return nil end
  local path, frag = target:match('^([^#]*)#?(.*)$')
  path = urldecode(path)
  local repo
  if path:sub(1, 1) == '/' then repo = norm(path:sub(2)) else repo = norm(M.srcdir .. '/' .. path) end
  return repo, frag
end

local function fix_link(l)
  local repo, frag = link_target(l.target)
  if not repo then return nil end
  local is_self = false
  for _, s in ipairs(M.self_sources) do if s == repo then is_self = true end end
  if is_self and M.adr_ids[repo] then
    l.target = '#' .. M.adr_ids[repo]
    return l
  end
  if is_self then
    if frag ~= '' then l.target = '#' .. frag; return l end
    return l.content
  end
  local out = M.docs[repo]
  if out then
    l.target = relpath(dirname(M.self_out), out)
    return l
  end
  local text = utils.stringify(l.content)
  local res = pandoc.List(l.content)
  if not text:find(repo, 1, true) then
    local shown = repo
    if l.target:match('^[^#]*/$') then shown = shown .. '/' end
    res:insert(pandoc.Str(' (' .. shown .. ')'))
  end
  return res
end

-- ------------------------------------------------------------------ figures
local function shorten(s)
  if #s <= 160 then return s end
  local first = s:match('^(.-%.) ')
  if first and #first <= 160 then return first end
  return (s:sub(1, 157):gsub(' [^ ]*$', '')) .. '…'
end

local function find_image(blocks)
  local found = {}
  pandoc.Blocks(blocks):walk({ Image = function(i) table.insert(found, i) end })
  return found
end

-- returns the replacement blocks and the orientation
local function expand_figure(fig)
  local imgs = find_image(fig.content)
  if #imgs ~= 1 then error('a figure with ' .. #imgs .. ' images is not supported') end
  local img = imgs[1]
  local repo = link_target(img.src)
  local e = repo and M.images[repo]
  if not e then error('image not prepared by export.py (missing or not found): ' .. img.src) end
  local alt = utils.stringify(img.caption)
  local title = (e.title ~= '' and e.title) or shorten(alt)
  local out = pandoc.List()
  local n = #e.slices
  for i, s in ipairs(e.slices) do
    local cap = title
    if n > 1 then cap = cap .. ' (part ' .. i .. ' of ' .. n .. ')' end
    local pic = pandoc.Image(img.caption, s.png, '',
      pandoc.Attr('', {}, { width = string.format('%.3fin', s.w), height = string.format('%.3fin', s.h) }))
    -- no automatic number: the sources number their figures in their own notes
    local caption = words(cap)
    out:insert(pandoc.Figure({ pandoc.Plain({ pic }) }, { pandoc.Plain(caption) },
      pandoc.Attr('', { 'vr-done' })))
  end
  return out, e.orient
end

local BEGIN = pandoc.RawBlock('openxml', '<!--VR-LANDSCAPE-BEGIN-->')
local END = pandoc.RawBlock('openxml', '<!--VR-LANDSCAPE-END-->')

local function is_note(b)
  -- an italic paragraph right under a figure (its source note) stays on the figure's page
  return b and b.t == 'Para' and #b.content == 1 and b.content[1].t == 'Emph'
end

-- "![alt](x.svg)" on one line and "*note*" on the next is one paragraph in Markdown;
-- make it a figure followed by the note, as it reads on GitHub
local function split_leading_images(blocks)
  local out = pandoc.List()
  for _, b in ipairs(blocks) do
    if (b.t == 'Para' or b.t == 'Plain') and #b.content > 1 and b.content[1].t == 'Image'
        and (b.content[2].t == 'SoftBreak' or b.content[2].t == 'LineBreak') then
      local img = b.content[1]
      out:insert(pandoc.Figure({ pandoc.Plain({ img }) }, { pandoc.Plain(img.caption) }))
      local rest = pandoc.List({ table.unpack(b.content, 3) })
      if #rest > 0 then out:insert(pandoc.Para(rest)) end
    else
      out:insert(b)
    end
  end
  return out
end

local function top_level(blocks)
  blocks = split_leading_images(blocks)
  local out = pandoc.List()
  local i = 1
  while i <= #blocks do
    local b = blocks[i]
    if b.t == 'Figure' then
      local repl, orient = expand_figure(b)
      if orient == 'landscape' then
        if #out > 0 and out[#out].t == 'RawBlock' and out[#out].text == END.text then
          out:remove(#out) -- join with the landscape section just closed
        else
          out:insert(BEGIN)
        end
        out:extend(repl)
        while is_note(blocks[i + 1]) do
          out:insert(blocks[i + 1]); i = i + 1
        end
        out:insert(END)
      else
        out:extend(repl)
      end
    else
      out:insert(b)
    end
    i = i + 1
  end
  return out
end

PREPARED = {}

function Pandoc(doc)
  M = pandoc.json.decode(read(utils.stringify(doc.meta['vr-manifest'])))
  for _, e in pairs(M.images) do
    for _, sl in ipairs(e.slices) do PREPARED[sl.png] = true end
  end
  -- cover and TOC for refdoc.lua
  doc.meta['vr-cover-title'] = pandoc.MetaString(M.cover.title)
  doc.meta['vr-cover-kicker'] = pandoc.MetaString(M.cover.kicker)
  doc.meta['vr-cover-subtitle'] = pandoc.MetaString(M.cover.subtitle)
  local lines = {}
  for _, l in ipairs(M.cover.lines) do table.insert(lines, pandoc.MetaString(l)) end
  doc.meta['vr-cover-lines'] = pandoc.MetaList(lines)
  doc.meta['vr-toc-title'] = pandoc.MetaString('Contents')
  doc.meta['vr-toc-break'] = pandoc.MetaBool(true)
  doc.meta['vr-toc-anchor-prefix'] = pandoc.MetaString('_')
  if M.kind == 'adr' then
    doc.meta['vr-toc-min'] = pandoc.MetaString('1'); doc.meta['vr-toc-max'] = pandoc.MetaString('1')
  else
    doc.meta['vr-toc-min'] = pandoc.MetaString('2'); doc.meta['vr-toc-max'] = pandoc.MetaString('3')
  end

  local blocks = pandoc.List(doc.blocks)
  -- single documents: the first level-1 heading is the cover title
  if M.kind == 'single' then
    for i, b in ipairs(blocks) do
      if b.t == 'Header' then
        if b.level == 1 then blocks:remove(i) end
        break
      end
    end
  end
  blocks = top_level(blocks)
  doc.blocks = blocks
  doc = doc:walk({
    Figure = function(f)
      if f.classes:includes('vr-done') then return nil end
      local repl, orient = expand_figure(f)
      if orient == 'landscape' then error('a landscape figure nested in a list or table is not supported') end
      return repl
    end,
    Image = function(img)
      -- an inline image (not a figure of its own): first part, portrait only
      if PREPARED[img.src] then return nil end
      local repo = link_target(img.src)
      local e = repo and M.images[repo]
      if not e then error('image not prepared by export.py: ' .. img.src) end
      if #e.slices ~= 1 or e.orient ~= 'portrait' then error('inline image too large: ' .. img.src) end
      img.src = e.slices[1].png
      img.attributes.width = string.format('%.3fin', e.slices[1].w)
      img.attributes.height = string.format('%.3fin', e.slices[1].h)
      return img
    end,
    Link = fix_link,
    RawInline = function(r)
      if r.format == 'html' then return pandoc.Str(r.text) end
    end,
    RawBlock = function(r)
      if r.format == 'html' then return pandoc.Para({ pandoc.Str(r.text) }) end
    end,
    Div = function(d)
      if not d.classes:includes('vr-meta') then return nil end
      local t = meta_table(M.meta[tonumber(d.attributes.idx) + 1])
      if d.classes:includes('vr-cover') then
        return pandoc.Div({ t }, pandoc.Attr('', { 'vr-cover-extra' }))
      end
      return t
    end,
  })
  return doc
end
