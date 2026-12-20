-- Spliced into mame.lua when a script has "mame" values: { start, end, token, value }.
local analog = {
@ANALOG@}
-- Where each dial's field stands: a game may have more than one field of a token.
local dial_at = {}
local told = {}
local function tell(mark, tok)
  if not told[tok] then print(mark .. tok) end
  told[tok] = true
end
-- A field set from Lua replaces its whole port with the value, unshifted: a field that does not
-- start at bit 0 cannot be set. A dial or trackball turns by the value each frame from where its
-- port reads at rest (Lua sets the value as read, past PORT_REVERSE), and stays where it is; any other field holds the value while its span lasts and rests at its default outside it.
local function apply_analog(f)
  local now = {}
  for _, a in ipairs(analog) do
    if not now[a[3]] then now[a[3]] = false end
    if f >= a[1] and f < a[2] then now[a[3]] = a[4] end
  end
  for tok, v in pairs(now) do
    local list = fields_by_type[tok]
    if not list then
      tell("MAME_NO_FIELD=", tok)
    else
      for _, field in ipairs(list) do
        if field.mask & 1 == 0 then
          tell("MAME_SHIFTED_FIELD=", tok)
        elseif tok:match("DIAL") or tok:match("TRACKBALL") or tok:match("MOUSE") then
          dial_at[field] = ((dial_at[field] or (field.port:read() & field.mask)) + (v or 0)) & field.mask
          field:set_value(dial_at[field])
        elseif v then
          field:set_value(v)
        else
          field:clear_value()
        end
      end
    end
  end
end

