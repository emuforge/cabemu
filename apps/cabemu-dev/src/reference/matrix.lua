-- Put in front of mame.lua for Star Wars' board. A run of the matrix processor may end with the very
-- cycle in which the 6809 reads its busy flag. MAME's answer then depends on how it rounds the
-- two times, so the flag is counted here in whole cycles, and is still set in that cycle.
do
  local proms = manager.machine.memory.regions[":user2"]
  local times = {}
  for page = 0, 255 do
    local at, cycles = page << 2, 0
    for _ = 1, 100000 do
      local strobes = (proms:read_u8(at) & 15) << 4 | (proms:read_u8(0x400 + at) & 15)
      cycles = cycles + 5 + (strobes & 0x20) // 0x20 * 33
      at = at & 0x300 | (at + 1) & 0xFF
      if strobes & 4 ~= 0 then break end
    end
    times[page] = cycles
  end
  local space = manager.machine.devices[":maincpu"].spaces["program"]
  local ends = 0
  local function now()
    return math.floor(manager.machine.time:as_double() * 1512000 + 0.5) * 8
  end
  -- Global, as a tap nothing holds is taken away.
  matrix_taps = {
    space:install_write_tap(0x4700, 0x4700, "matrix", function(_, data)
      ends = now() + times[data & 255]
    end),
    space:install_read_tap(0x4320, 0x433F, "matrix_busy", function(_, data)
      return data & 0x7F | (now() <= ends and 0x80 or 0)
    end),
  }
end
