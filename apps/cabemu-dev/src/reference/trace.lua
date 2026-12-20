-- Traces one of MAME's CPUs for `cabemu-dev reference trace`: frames @FROM@ to @TO@ from power
-- on, in the layout `cab_drivers::trace` writes (Z80, 68000, 6809, uPD7810, i960 and others), into mame.tr. A V60/V70 line holds
-- R0..R28, AP, FP, SP and PSW before the disassembly; cabemu has no V60 trace to compare it with.
local from, to = @FROM@, @TO@
local file = "@ROOT@/mame.tr"
local want = "@CPU@"

-- The CPU tagged `want`: `:want`, or the shortest tag ending in it (`:mainpcb:maincpu`).
local function find_cpu()
  local best = nil
  for tag, dev in pairs(manager.machine.devices) do
    if tag:sub(-(#want + 1)) == ":" .. want and (not best or #tag < #best[1]) then
      best = { tag, dev }
    end
  end
  if not best then error("no CPU tagged " .. want) end
  return best
end

local cpu = find_cpu()
local fmt
if cpu[2].state["R0F"] then
  -- TMS320C3x: PC, the mantissas of R0 to R7, AR0 to AR7, DP, IR0, IR1, BK, SP, ST and RC.
  local regs = {}
  for i = 0, 7 do regs[#regs + 1] = "r" .. i end
  for i = 0, 7 do regs[#regs + 1] = "ar" .. i end
  for _, r in ipairs({ "dp", "ir0", "ir1", "bk", "sp", "st", "rc" }) do regs[#regs + 1] = r end
  fmt = 'tracelog "%06X ' .. string.rep("%08X ", #regs) .. '%d ",pc,' .. table.concat(regs, ",")
    .. ",totalcycles"
elseif cpu[2].state["rip"] and cpu[2].state["sat"] then
  -- i960: IP, AC, the local registers (PFP, SP, RIP, R3..R15) and the globals (G0..G14, FP).
  local regs = { "pfp", "sp", "rip" }
  for i = 3, 15 do regs[#regs + 1] = "r" .. i end
  for i = 0, 14 do regs[#regs + 1] = "g" .. i end
  regs[#regs + 1] = "fp"
  fmt = 'tracelog "%08X %08X ' .. string.rep("%08X ", #regs) .. '%d ",ip,ac,' .. table.concat(regs, ",")
    .. ",totalcycles"
elseif cpu[2].state["FCW"] and cpu[2].state["R0"] then
  -- Z8002: PC, FCW and R0 to R15.
  local regs = { "pc", "fcw" }
  for i = 0, 15 do regs[#regs + 1] = "r" .. i end
  fmt = 'tracelog "' .. string.rep("%04X ", #regs) .. '%d ",' .. table.concat(regs, ",")
    .. ",totalcycles"
elseif cpu[2].state["AX"] and cpu[2].state["IP"] then
  -- 8086 family: the address, the general registers, ES, SS and DS. MAME has no name for FLAGS.
  fmt = 'tracelog "%05X %04X %04X %04X %04X %04X %04X %04X %04X %04X %04X %04X %d ",'
    .. '(cs * 10 + ip) & fffff,ax,cx,dx,bx,sp,bp,si,di,es,ss,ds,totalcycles'
elseif cpu[2].state["TPRE"] then
  -- MCS-48 and UPI-41: PC, A, R0 to R7, the ports' latches.
  fmt = 'tracelog "%04X %02X %02X%02X%02X%02X%02X%02X%02X%02X %02X %02X %d ",'
    .. 'pc,a,r0,r1,r2,r3,r4,r5,r6,r7,p1,p2,totalcycles'
elseif cpu[2].state["R0"] and cpu[2].state["PSW"] and not cpu[2].state["AP"] then
  -- DEC T-11: PC, PSW, R0 to R5 and SP.
  fmt = 'tracelog "%04X %02X %04X %04X %04X %04X %04X %04X %04X %d ",'
    .. 'pc,psw,r0,r1,r2,r3,r4,r5,sp,totalcycles'
elseif cpu[2].state["R0"] and cpu[2].state["PSW"] then
  -- NEC V60/V70: R0..R28, AP, FP, SP and PSW.
  local regs = {}
  for i = 0, 28 do regs[#regs + 1] = "r" .. i end
  for _, r in ipairs({ "ap", "fp", "sp", "psw" }) do regs[#regs + 1] = r end
  fmt = 'tracelog "' .. string.rep("%08X ", #regs) .. '",' .. table.concat(regs, ",")
elseif cpu[2].state["FR8"] and cpu[2].state["SR13"] then
  -- ARM2/ARM3: R0..R14 of the current mode (R15 bits 1..0: user, FIQ, IRQ, supervisor) and R15
  -- with the address of the instruction and the status bits.
  local regs = {}
  for i = 0, 12 do regs[#regs + 1] = "r" .. i end
  for i = 13, 14 do
    regs[#regs + 1] = string.format(
      "((r15&3)==0)*r%d+((r15&3)==1)*fr%d+((r15&3)==2)*ir%d+((r15&3)==3)*sr%d", i, i, i, i)
  end
  regs[#regs + 1] = "r15"
  fmt = 'tracelog "' .. string.rep("%08X ", #regs) .. '%d ",' .. table.concat(regs, ",")
    .. ",totalcycles"
elseif cpu[2].state["IR"] and cpu[2].state["P"] and cpu[2].state["SP"] then
  -- 6502 family: PC, A, X, Y, P, S.
  fmt = 'tracelog "%04X %02X %02X %02X %02X %02X %d ",pc,a,x,y,p,sp & 0xff,totalcycles'
elseif cpu[2].state["DP"] and cpu[2].state["U"] then
  -- 6809 family: PC, A and B, X, Y, U, S, CC, DP.
  fmt = 'tracelog "%04X %02X%02X %04X %04X %04X %04X %02X %02X %d ",'
    .. 'pc,a,b,x,y,u,s,cc,dp,totalcycles'
elseif cpu[2].state["B14"] and cpu[2].state["ST"] then
  -- TMS34010/34020: PC, ST, A0..A14, B0..B14, SP. A long PIXBLT or FILL has a line each time it goes on.
  local regs = { "pc", "st" }
  for i = 0, 14 do regs[#regs + 1] = "a" .. i end
  for i = 0, 14 do regs[#regs + 1] = "b" .. i end
  regs[#regs + 1] = "sp"
  fmt = 'tracelog "' .. string.rep("%08X ", #regs) .. '%d ",' .. table.concat(regs, ",")
    .. ",totalcycles"
elseif cpu[2].state["D0"] then
  fmt = 'tracelog "%06X %04X %08X %08X %08X %08X %08X %08X %08X %08X %08X %08X %08X %08X %08X '
    .. '%08X %08X %08X %d ",pc,sr,d0,d1,d2,d3,d4,d5,d6,d7,a0,a1,a2,a3,a4,a5,a6,'
    -- A7 is the active stack pointer: MAME's SP is the supervisor one, USP the user one.
    .. '((sr & 0x2000) != 0) * sp + ((sr & 0x2000) == 0) * usp,totalcycles'
elseif cpu[2].state["EA"] and cpu[2].state["TMM"] then
  -- uPD7810 family: PC, V and A, BC, DE, HL, EA, SP, PSW.
  fmt = 'tracelog "%04X %02X%02X %04X %04X %04X %04X %04X %02X %d ",'
    .. 'pc,v,a,bc,de,hl,ea,sp,psw,totalcycles'
elseif cpu[2].state["CC"] and cpu[2].state["B"] then
  -- 6800 family: PC, A, B, X, S, CC.
  fmt = 'tracelog "%04X %02X %02X %04X %04X %02X %d ",pc,a,b,x,s,cc,totalcycles'
elseif cpu[2].state["CC"] then
  -- 6805 family: PC, A, X, S, CC.
  fmt = 'tracelog "%04X %02X %02X %02X %02X %d ",pc,a,x,s,cc,totalcycles'
else
  fmt = 'tracelog "%04X %02X%02X %04X %04X %04X %04X %04X %04X %d ",'
    .. 'pc,a,f,bc,de,hl,ix,iy,sp,totalcycles'
end
local dbg = manager.machine.debugger
-- A trace action reads and writes through the visible CPU, so the traced CPU is made the
-- visible one, again each frame.
local function on()
  dbg.visible_cpu = cpu[2]
  dbg:command("trace " .. file .. "," .. cpu[1] .. ",noloop,{" .. fmt .. "}")
end
if from == 0 then on() end
-- Frames are counted by emulated time, as cabemu's frame k runs from k to k + 1 frame periods:
-- when MAME's first frame_done comes differs between screens.
local period = nil
for _, s in pairs(manager.machine.screens) do period = period or s.frame_period end
local state = from == 0 and 1 or 0
emu.register_frame_done(function()
  dbg.visible_cpu = cpu[2]
  local f = manager.machine.time:as_double() / period
  if state == 0 and f >= from - 0.5 then on(); state = 1
  elseif state == 1 and f >= to + 0.5 then dbg:command("trace off," .. cpu[1]); state = 2
  -- The debugger writes the trace out only once a frame has passed after `trace off`.
  elseif state == 2 then manager.machine:exit() end
end)
