-- Put in front of mame.lua for a game numbers.tsv lists: each read of a random number gives the
-- next one of the sequence that `cab_board::trace::number` has.
local number = 0x2545F491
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

