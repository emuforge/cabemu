-- Put in front of mame.lua for a game numbers.tsv lists: each read of a random number gives the
-- next one of the sequence that `cab_board::trace::number` has for the frame of the read.
local number = 1
local number_frame = -1
local number_period = nil
for _, s in pairs(manager.machine.screens) do number_period = number_period or s.frame_period end
-- Global, as a tap nothing holds is taken away.
number_taps = {}
do
  local cpu = nil
  for tag, dev in pairs(manager.machine.devices) do
    if tag:match(":@CPU@$") then cpu = dev end
  end
  local space = cpu.spaces["program"]
  -- For a POKEY (numbers.tsv) each address is its RANDOM, which reads $FF while SKCTL holds the chip
  -- in init mode: that stays, as programs test it.
  local held = {}
  for _, a in ipairs({ @ADDRESSES@ }) do
    if @POKEY@ then
      held[a] = true
      local skctl = a | 0x0F
      number_taps[#number_taps + 1] = space:install_write_tap(skctl, skctl, "skctl" .. a, function(_, data)
        held[a] = data & 3 == 0
      end)
    end
    number_taps[#number_taps + 1] = space:install_read_tap(a, a, "numbers" .. a, function(_, data)
      if held[a] then return data end
      local frame = math.floor(manager.machine.time:as_double() / number_period)
      if frame ~= number_frame then
        number_frame = frame
        number = (frame * 0x9E3779B1) & 0xFFFFFFFF | 1
      end
      number = (number ~ (number << 13)) & 0xFFFFFFFF
      number = number ~ (number >> 17)
      number = (number ~ (number << 5)) & 0xFFFFFFFF
      return number & 0xFF
    end)
  end
end

