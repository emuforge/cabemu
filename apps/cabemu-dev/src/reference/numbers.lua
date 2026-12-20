-- Put in front of mame.lua for a game numbers.tsv lists: each read of a random number gives the
-- next one of the frame's sequence that `cab_board::trace::number` has.
local number = 1
local number_frame = 0
emu.register_frame_done(function()
  number_frame = number_frame + 1
  number = (number_frame * 0x9E3779B1) & 0xFFFFFFFF | 1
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

