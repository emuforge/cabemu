-- Put in front of mame.lua for a game numbers.tsv lists: each read of a random number gives the
-- next one of the frame's sequence that `cab_board::trace::number` has.
local number = 1
emu.register_frame_done(function()
  -- By the time, as some screens end a frame at power on.
  local period = nil
  for _, s in pairs(manager.machine.screens) do period = period or s.frame_period end
  local frame = math.floor(manager.machine.time:as_double() / period + 0.5)
  number = (frame * 0x9E3779B1) & 0xFFFFFFFF | 1
end)
-- Global, as a tap nothing holds is taken away.
number_taps = {}
do
  local cpu = nil
  for tag, dev in pairs(manager.machine.devices) do
    if tag:match(":@CPU@$") then cpu = dev end
  end
  local space = cpu.spaces["program"]
  for _, a in ipairs({ @ADDRESSES@ }) do
    number_taps[#number_taps + 1] = space:install_read_tap(a, a, "numbers" .. a, function()
      number = (number ~ (number << 13)) & 0xFFFFFFFF
      number = number ~ (number >> 17)
      number = (number ~ (number << 5)) & 0xFFFFFFFF
      return number & 0xFF
    end)
  end
end

