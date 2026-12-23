-- Pandoc Lua filter for the vuretro reference document (docx output).
local utils = pandoc.utils

local function esc(s)
  return (s:gsub('&', '&amp;'):gsub('<', '&lt;'):gsub('>', '&gt;'):gsub('"', '&quot;'))
end

local function raw(x) return pandoc.RawBlock('openxml', x) end

local function ulen(s) return utils.text and #s or #s end -- byte length is fine as a weight

-- column widths from content length
local function cell_len(cell)
  local s = utils.stringify(cell.contents or cell)
  local n = 0
  for _ in s:gmatch('[%z\1-\127\194-\244][\128-\191]*') do n = n + 1 end
  return n
end

local function set_widths(tbl)
  local ncol = #tbl.colspecs
  local sum, mx, cnt = {}, {}, {}
  for c = 1, ncol do sum[c], mx[c], cnt[c] = 0, 0, 0 end
  local lw = {}
  for c = 1, ncol do lw[c] = 0 end
  local function scan(rows)
    for _, row in ipairs(rows) do
      local c = 1
      for _, cell in ipairs(row.cells) do
        if c <= ncol then
          local n = cell_len(cell)
          for word in utils.stringify(cell.contents or cell):gmatch('%S+') do
            local k = 0
            for _ in word:gmatch('[%z\1-\127\194-\244][\128-\191]*') do k = k + 1 end
            if k > lw[c] then lw[c] = k end
          end
          sum[c] = sum[c] + n; cnt[c] = cnt[c] + 1
          if n > mx[c] then mx[c] = n end
        end
        c = c + (cell.col_span or 1)
      end
    end
  end
  scan(tbl.head.rows)
  for _, b in ipairs(tbl.bodies) do scan(b.body) end
  local w, total = {}, 0
  for c = 1, ncol do
    local avg = cnt[c] > 0 and sum[c] / cnt[c] or 1
    local v = 0.7 * avg + 0.3 * math.min(mx[c], 120)
    if v < 4 then v = 4 end
    w[c] = math.sqrt(v) ^ 1.3
    total = total + w[c]
  end
  for c = 1, ncol do
    local frac = w[c] / total
    if ncol > 1 and frac < 0.06 then frac = 0.06 end
    tbl.colspecs[c] = { tbl.colspecs[c][1], frac }
  end
  -- renormalise after the floor
  local t2 = 0
  for c = 1, ncol do t2 = t2 + tbl.colspecs[c][2] end
  for c = 1, ncol do tbl.colspecs[c] = { tbl.colspecs[c][1], tbl.colspecs[c][2] / t2 } end
  -- minimum width so the longest unbreakable word fits (8.5 pt text, ~4.7 pt/char, 482 pt line)
  if ncol > 1 then
    local need, fixed, free = {}, 0, 0
    for c = 1, ncol do
      local m = (math.min(lw[c], 22) * 4.7 + 10) / 482
      if m > tbl.colspecs[c][2] then need[c] = m; fixed = fixed + m else free = free + tbl.colspecs[c][2] end
    end
    if fixed > 0 and fixed < 0.85 and free > 0 then
      local scale = (1 - fixed) / free
      for c = 1, ncol do
        local f = need[c] or tbl.colspecs[c][2] * scale
        tbl.colspecs[c] = { tbl.colspecs[c][1], f }
      end
    end
  end
  return tbl
end

local function bold_head(tbl)
  for _, row in ipairs(tbl.head.rows) do
    for _, cell in ipairs(row.cells) do
      cell.contents = cell.contents:walk({
        Plain = function(p) return pandoc.Plain({ pandoc.Strong(p.content) }) end,
        Para = function(p) return pandoc.Plain({ pandoc.Strong(p.content) }) end,
      })
    end
  end
  return tbl
end

local function cover_xml()
  local function p(text, size, color, bold, before, after, italic)
    return string.format(
      '<w:p><w:pPr><w:spacing w:before="%d" w:after="%d"/></w:pPr><w:r><w:rPr><w:rFonts w:ascii="Arial" w:hAnsi="Arial" w:eastAsia="Arial" w:cs="Arial"/>%s%s<w:color w:val="%s"/><w:sz w:val="%d"/><w:szCs w:val="%d"/></w:rPr><w:t xml:space="preserve">%s</w:t></w:r></w:p>',
      before, after, bold and '<w:b/><w:bCs/>' or '', italic and '<w:i/>' or '', color, size, size, esc(text))
  end
  local bar = '<w:p><w:pPr><w:pBdr><w:top w:val="single" w:sz="36" w:space="1" w:color="2E74B5"/></w:pBdr><w:spacing w:before="2400" w:after="240"/></w:pPr></w:p>'
  local x = bar
    .. p('vuretro', 32, '2E74B5', true, 0, 120)
    .. p('Bản đối chiếu tài liệu dự án', 56, '1F3864', true, 0, 240)
    .. p('Tổng hợp tài liệu nền theo vai trò', 32, '404040', false, 0, 1600)
    .. p('Ngày: 23/12/2026', 24, '262626', false, 0, 80)
    .. p('Trạng thái: Draft v0.1 — chưa được stakeholder duyệt', 24, '262626', false, 0, 80)
    .. p('Biên soạn từ nhánh main, commit ' .. (VR_COMMIT or '?'), 24, '262626', false, 0, 80)
    .. p('Người biên soạn: PM (vai trò quản lý dự án trong đội agent)', 24, '262626', false, 0, 80)
  return x
end

local function toc_xml(entries)
  local parts = { '<w:p><w:pPr><w:pStyle w:val="TOCHeading"/></w:pPr><w:r><w:t>Mục lục</w:t></w:r></w:p>' }
  for i, e in ipairs(entries) do
    local pre = ''
    if i == 1 then
      pre = '<w:r><w:fldChar w:fldCharType="begin" w:dirty="true"/></w:r><w:r><w:instrText xml:space="preserve"> TOC \\o "1-2" \\h \\z \\u </w:instrText></w:r><w:r><w:fldChar w:fldCharType="separate"/></w:r>'
    end
    local post = ''
    if i == #entries then post = '<w:r><w:fldChar w:fldCharType="end"/></w:r>' end
    table.insert(parts, string.format(
      '<w:p><w:pPr><w:pStyle w:val="TOC%d"/></w:pPr>%s<w:hyperlink w:anchor="%s" w:history="1"><w:r><w:t xml:space="preserve">%s</w:t></w:r><w:r><w:tab/></w:r><w:r><w:fldChar w:fldCharType="begin"/></w:r><w:r><w:instrText xml:space="preserve"> PAGEREF %s \\h </w:instrText></w:r><w:r><w:fldChar w:fldCharType="separate"/></w:r><w:r><w:t></w:t></w:r><w:r><w:fldChar w:fldCharType="end"/></w:r></w:hyperlink>%s</w:p>',
      e.level, pre, e.id, esc(e.text), e.id, post))
  end
  return table.concat(parts)
end

function Pandoc(doc)
  VR_COMMIT = doc.meta['vr-commit'] and utils.stringify(doc.meta['vr-commit']) or nil
  local n, entries, used = 0, {}, {}
  doc = doc:walk({
    Header = function(h)
      n = n + 1
      h.identifier = string.format('_vr%03d', n)
      if h.level <= 2 then
        table.insert(entries, { level = h.level, id = h.identifier, text = utils.stringify(h.content) })
      end
      return h
    end,
    Code = function(c)
      -- `\|` is the GFM escape for a pipe inside a table cell; show a plain pipe
      c.text = c.text:gsub('\\|', '|')
      return c
    end,
    Image = function(img)
      img.attributes['width'] = '100%'
      return img
    end,
    Table = function(t)
      t = set_widths(t)
      return bold_head(t)
    end,
    Para = function(p)
      local s = utils.stringify(p)
      if s:match('^Nguồn:') then
        return pandoc.Div({ p }, pandoc.Attr('', {}, { ['custom-style'] = 'Source Note' }))
      end
      return nil
    end,
  })
  local blocks = { raw(cover_xml()), raw(toc_xml(entries)) }
  if doc.meta['vr-excerpt'] then blocks = {} end
  for _, b in ipairs(doc.blocks) do table.insert(blocks, b) end
  doc.blocks = blocks
  return doc
end
