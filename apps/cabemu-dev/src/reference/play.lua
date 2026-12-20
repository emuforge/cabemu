-- Drives MAME for `cabemu-dev reference play`: inputs and pictures by the game's own count of
-- its frames, a longword in RAM, from a first power-on.
local counter, limit = @COUNTER@, @LIMIT@
local wanted = { @WANTED@ }
local pokes = { @POKES@ }
local spans = {
@SPANS@
}
local ioport = manager.machine.ioport
local fields = {}
for _, port in pairs(ioport.ports) do
  for _, field in pairs(port.fields) do
    local ok, tok = pcall(function() return ioport:input_type_to_token(field.type, field.player) end)
    if ok and type(tok) == "string" and #tok > 0 then
      fields[tok] = fields[tok] or {}
      table.insert(fields[tok], field)
    end
  end
end
local used = {}
for _, sp in ipairs(spans) do for _, tok in ipairs(sp.b) do used[tok] = true end end
local ram = manager.machine.devices[":maincpu"].spaces["program"]
local screen = nil
for _, s in pairs(manager.machine.screens) do screen = s break end
local frames = io.open("@ROOT@/frames.bin", "wb")
local log = io.open("@ROOT@/count.txt", "w")
local host, before, at = 0, 0, 1
emu.register_frame_done(function()
  -- The bitmap holds the picture of the callback before, when the count was `before`.
  if at <= #wanted and before >= wanted[at] and before < wanted[at] + 100000 then
    local px, w, h = screen:pixels()
    if not frames:write(string.pack("<I4I2I2", wanted[at], w, h)) or not frames:write(px) then
      print("MAME_WRITE_FAILED")
    end
    at = at + 1
  end
  local count = counter and ram:read_u32(counter) or host + 1
  log:write(host .. " " .. count .. "\n")
  before = count
  for _, p in ipairs(pokes) do if p[1] == count then ram:write_u32(p[2], p[3]) end end
  local held = {}
  for _, sp in ipairs(spans) do
    if count >= sp.s and count < sp.e then for _, tok in ipairs(sp.b) do held[tok] = true end end
  end
  for tok, _ in pairs(used) do
    for _, field in ipairs(fields[tok] or {}) do field:set_value(held[tok] and 1 or 0) end
  end
  host = host + 1
  if at > #wanted or host >= limit then
    frames:close()
    log:close()
    manager.machine:exit()
  end
end)
