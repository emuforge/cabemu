-- Drives MAME for `cabemu-dev reference`: the input schedule, the main CPU's RAM after every
-- frame, and the screen's raw pixels at the checkpoints.
local total_frames = @TOTAL@
local checkpoints = { @CHECKPOINTS@ }
local spans = {
@SPANS@
}
local record = @RECORD@
local root = "@ROOT@"
-- The compared run starts after the first frame whose end finds the main CPU's PC below
-- start_pc (nil: at power on), or after start_max frames.
local start_pc = @STARTPC@
local start_max = @STARTMAX@

-- A file not written in full (a full disk) prints MAME_WRITE_FAILED: the run is not cached.
local write_failed = false
local function failed()
  if not write_failed then print("MAME_WRITE_FAILED") end
  write_failed = true
end
local function put(f, s)
  if not f:write(s) then failed() end
end

local tracked = {
  "COIN1", "START1",
  "P1_JOYSTICK_UP", "P1_JOYSTICK_DOWN", "P1_JOYSTICK_LEFT", "P1_JOYSTICK_RIGHT",
  "P1_BUTTON1", "P1_BUTTON2", "P1_BUTTON3"@MORE@
}

local name_fallback = {
  ["coin 1"] = "COIN1",
  ["1 player start"] = "START1",
  ["p1 up"] = "P1_JOYSTICK_UP",
  ["p1 down"] = "P1_JOYSTICK_DOWN",
  ["p1 left"] = "P1_JOYSTICK_LEFT",
  ["p1 right"] = "P1_JOYSTICK_RIGHT",
  ["p1 button 1"] = "P1_BUTTON1",
  ["p1 button 2"] = "P1_BUTTON2",
  ["p1 button 3"] = "P1_BUTTON3",
  ["p1 attack"] = "P1_BUTTON1",
  ["p1 jump"] = "P1_BUTTON2",
  ["p1 light punch"] = "P1_BUTTON1",
  ["p1 medium punch"] = "P1_BUTTON2",
  ["p1 heavy punch"] = "P1_BUTTON3",
  ["p1 punch"] = "P1_BUTTON1",
  ["p1 kick"] = "P1_BUTTON2",
}

local fields_by_type = {}
local function add_field(tok, field)
  if not fields_by_type[tok] then fields_by_type[tok] = {} end
  for _, existing in ipairs(fields_by_type[tok]) do
    if existing == field then return end
  end
  table.insert(fields_by_type[tok], field)
end

local function index_inputs()
  local ioport = manager.machine.ioport
  local tok_to_type = {}
  for _, tok in ipairs(tracked) do
    local ok, ipt, ply = pcall(function() return ioport:token_to_input_type(tok) end)
    if ok and ipt then tok_to_type[tok] = { ipt = ipt, ply = ply or 0 } end
  end
  for _, port in pairs(ioport.ports) do
    for _, field in pairs(port.fields) do
      local matched = nil
      local ok_t, tok = pcall(function() return ioport:input_type_to_token(field.type, field.player) end)
      if ok_t and type(tok) == "string" and #tok > 0 then matched = tok end
      if not matched then
        local ok_tn, tn = pcall(function() return field.type_name end)
        if ok_tn and type(tn) == "string" and #tn > 0 then matched = tn end
      end
      if not matched then
        for t, spec in pairs(tok_to_type) do
          if field.type == spec.ipt and (field.player or 0) == spec.ply then
            matched = t
            break
          end
        end
      end
      if not matched and field.name then matched = name_fallback[string.lower(field.name)] end
      if matched then add_field(matched, field) end
    end
  end
  local found = {}
  for _, tok in ipairs(tracked) do
    if fields_by_type[tok] then table.insert(found, tok) end
  end
  print("MAME_MATCHED=" .. table.concat(found, ","))
end

@ANALOG_CODE@local function apply_inputs(f)
  local active = {}
  for _, sp in ipairs(spans) do
    if f >= sp.s and f < sp.e then
      for _, tn in ipairs(sp.b) do active[tn] = true end
    end
  end
  for _, tn in ipairs(tracked) do
    local list = fields_by_type[tn]
    if list then
      local v = active[tn] and 1 or 0
      for _, field in ipairs(list) do field:set_value(v) end
    end
  end@ANALOG_CALL@
end

-- The main CPU: `:maincpu`, or the shortest tag ending in it (`:mainpcb:maincpu`).
local function main_cpu()
  local best = nil
  for tag, dev in pairs(manager.machine.devices) do
    if tag:match(":maincpu$") and (not best or #tag < #best[1]) then best = { tag, dev } end
  end
  return best and best[2]
end

-- Every RAM range of the main CPU up to 256 KiB, after each frame: ram.bin, listed in ram.txt.
-- A range with a memory share is read through it, as a mapper may move it in the address space,
-- and a share mapped at several addresses (a mirror) is read once.
local ram_ranges, ram_out, ram_space = {}, nil, nil
local function read_share(sh, n)
  local fmt = sh.endianness == "little" and "<i8" or ">i8"
  local parts = {}
  for a = 0, n - 1, 8 do parts[#parts + 1] = string.pack(fmt, sh:read_i64(a)) end
  return table.concat(parts):sub(1, n)
end
local function dump_ram()
  if not ram_out then
    ram_space = main_cpu().spaces["program"]
    local shares = manager.machine.memory.shares
    local list = io.open(root .. "/ram.txt", "w")
    local seen = {}
    for _, e in ipairs(ram_space.map.entries) do
      if e.read and e.read.handlertype == "ram" and (e.address_end - e.address_start) < 0x40000
          and not (e.share and seen[e.share]) then
        if e.share then seen[e.share] = true end
        local sh = e.share and shares[":" .. e.share]
        if sh and sh.size < e.address_end - e.address_start + 1 then sh = nil end
        table.insert(ram_ranges, { e.address_start, e.address_end, sh })
        list:write(string.format("%x %x %s\n", e.address_start, e.address_end, e.share or "-"))
      end
    end
    -- A board that reaches its RAM only through handlers (Missile Command's) has its shares.
    if #ram_ranges == 0 then
      local names = {}
      for name, sh in pairs(shares) do
        if sh.size <= 0x40000 then names[#names + 1] = name end
      end
      table.sort(names)
      for _, name in ipairs(names) do
        local sh = shares[name]
        table.insert(ram_ranges, { 0, sh.size - 1, sh })
        list:write(string.format("%x %x %s\n", 0, sh.size - 1, name:sub(2)))
      end
    end
    list:close()
    ram_out = io.open(root .. "/ram.bin", "wb")
  end
  for _, r in ipairs(ram_ranges) do
    if r[3] then
      put(ram_out, read_share(r[3], r[2] - r[1] + 1))
    else
      put(ram_out, ram_space:read_range(r[1], r[2], 8))
    end
  end
end

-- The main CPU's stack pointers after each frame: sp.txt, a line a frame.
local sp_out, sp_entries = nil, {}
local function dump_sp()
  if not sp_out then
    sp_out = io.open(root .. "/sp.txt", "w")
    local st = main_cpu().state
    for _, n in ipairs({ "SP", "USP", "S" }) do
      if st[n] then table.insert(sp_entries, st[n]) end
    end
  end
  local vals = {}
  for _, e in ipairs(sp_entries) do table.insert(vals, string.format("%x", e.value)) end
  put(sp_out, table.concat(vals, " ") .. "\n")
end

-- The screen's raw pixels (native orientation, 32-bit) after a frame/width/height header. At
-- the frame callback the bitmap holds the frame before's picture, so it is labelled so.
local frames_out, screen = nil, nil
for _, s in pairs(manager.machine.screens) do screen = s break end
local function dump_frame(f)
  if not frames_out then frames_out = io.open(root .. "/frames.bin", "wb") end
  local px, w, h = screen:pixels()
  put(frames_out, string.pack("<I4I2I2", f - 1, w, h))
  put(frames_out, px)
end

local initialized = false
local frame = 0
local started = start_pc == nil
local waited = 0
emu.register_frame_done(function()
  if not initialized then
    index_inputs()
    initialized = true
    if record then
      -- Each input port's value with nothing pressed: the game's DIP switch defaults.
      local ports = io.open(root .. "/ports.txt", "w")
      local fields = io.open(root .. "/fields.txt", "w")
      for tag, port in pairs(manager.machine.ioport.ports) do
        ports:write(string.format("%s %x\n", tag, port:read()))
        -- Each input: port, bit mask, value with nothing pressed, what it is.
        for _, field in pairs(port.fields) do
          local ok, tok = pcall(function() return manager.machine.ioport:input_type_to_token(field.type, field.player) end)
          if ok and type(tok) == "string" and #tok > 0 then
            fields:write(string.format("%s %x %x %s\n", tag, field.mask, field.defvalue, tok))
          end
        end
      end
      ports:close()
      fields:close()
    end
  end
  if not started then
    waited = waited + 1
    if main_cpu().state["PC"].value < start_pc or waited >= start_max then
      started = true
      local f = io.open(root .. "/start.txt", "w")
      f:write(string.format("%.9f\n", manager.machine.time:as_double()))
      f:close()
      apply_inputs(0)
    end
    return
  end
  if record then
    if checkpoints[frame] then dump_frame(frame) end
    dump_ram()
    dump_sp()
  end
  frame = frame + 1
  if frame >= total_frames then
    apply_inputs(-1)
    for _, f in pairs({ ram_out, sp_out, frames_out }) do
      if not f:close() then failed() end
    end
    manager.machine:exit()
    return
  end
  apply_inputs(frame)
end)
