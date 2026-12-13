-- stdout carries one JSON reply per request line, so PoB's own print() and io.write go to stderr.
local replies = io.stdout
io.output(io.stderr)
function print(...)
	local parts = {}
	for i = 1, select("#", ...) do
		parts[i] = tostring((select(i, ...)))
	end
	io.stderr:write(table.concat(parts, "\t"), "\n")
end

local real_read = io.read
io.read = function() return nil end -- HeadlessWrapper blocks on stdin after a startup error
dofile("HeadlessWrapper.lua")
io.read = real_read
local dkjson = require("dkjson")
local lua_dir = arg[0]:gsub("[^/\\]+$", "")
local same_kind_bases = dofile(lua_dir .. "bases.lua")
local stats_from = dofile(lua_dir .. "stats.lua")

local function reply(value)
	replies:write(dkjson.encode(value), "\n")
	replies:flush()
end

local function plain(prompt)
	local text = tostring(prompt):gsub("%^x%x%x%x%x%x%x", ""):gsub("%^%d", "")
	return (text:gsub("\nPress .*$", ""):gsub("^%s+", ""):gsub("%s+$", ""))
end

local function take_prompt()
	local prompt = __mainObject__.promptMsg
	__mainObject__.promptMsg = nil
	return prompt
end

-- Same as ImportTab picking the penalty from the character's act; OnFrame recalculates.
local function apply_resist_penalty(build, index)
	build.configTab.varControls["resistancePenalty"]:SetSel(index)
	runCallback("OnFrame")
end

local function stats_of(xml, resist_penalty)
	local main = __mainObject__.main
	take_prompt()
	loadBuildFromXML(xml)
	local prompt = take_prompt()
	if prompt or main.mode ~= "BUILD" then
		error(plain(prompt or "PoB closed the build"), 0)
	end
	local build = main.modes["BUILD"]
	if resist_penalty then
		apply_resist_penalty(build, resist_penalty)
	end
	return stats_from(build.calcsTab.mainOutput)
end

-- Same slot filter as ItemsTab:AddItemTooltip; its limited-unique rules are not copied.
local function slots_for(items_tab, item, weapon_set)
	local names = {}
	for name, slot in pairs(items_tab.slots) do
		if items_tab:IsItemValidForSlot(item, name) and not slot.inactive
			and (not slot.weaponSet or slot.weaponSet == weapon_set)
			and (slot.weaponSet or slot.shown()) then
			names[#names + 1] = name
		end
	end
	table.sort(names)
	return names
end

-- calcFunc with repSlotName/repItem is PoB's what-if calculator: the loaded build is never edited.
local function trial_of(xml, raw, resist_penalty)
	local before = stats_of(xml, resist_penalty)
	local item = new("Item"):Item(raw)
	if not item.base then
		return nil
	end
	local build = __mainObject__.main.modes["BUILD"]
	local items_tab = build.itemsTab
	items_tab:UpdateSockets()
	local calc = build.calcsTab:GetMiscCalculator()
	local weapon_set = build.calcsTab.mainEnv.weaponSet or items_tab.activeItemSet.weaponSet
	local slots = {}
	for _, name in ipairs(slots_for(items_tab, item, weapon_set)) do
		local current = items_tab.items[items_tab.slots[name].selItemId]
		slots[#slots + 1] = {
			slot = name,
			replacing = current and current.name or dkjson.null,
			stats = stats_from(calc({ repSlotName = name, repItem = item })),
		}
	end
	return { before = before, slots = slots }
end

-- A crafted line like "+(20-30)% to Fire Resistance" becomes its rolled value, as the game shows it.
local function rolled_lines(mod_lines)
	local lines = {}
	for _, mod_line in ipairs(mod_lines) do
		local line = mod_line.line
		if mod_line.range and line:match("%(%-?[%d%.]+%-%-?[%d%.]+%)") then
			line = itemLib.applyRange(line, mod_line.range, mod_line.valueScalar)
		end
		lines[#lines + 1] = line
	end
	return lines
end

-- PoB files quarterstaves under Staff and bucklers under Shield; the trade site splits them.
local function item_type_of(item)
	local base = item.base or {}
	if base.subType == "Warstaff" then
		return "Quarterstaff"
	end
	if base.tags and base.tags.buckler then
		return "Buckler"
	end
	return item.type
end

local function slot_item_of(xml, slot)
	stats_of(xml)
	local items_tab = __mainObject__.main.modes["BUILD"].itemsTab
	local slot_control = items_tab.slots[slot]
	if not slot_control then
		error("the build has no slot named " .. slot, 0)
	end
	local item = items_tab.items[slot_control.selItemId]
	if not item then
		return dkjson.null
	end
	return {
		rarity = item.rarity,
		name = item.title or item.name,
		base = item.baseName,
		base_level = item.base and item.base.req and item.base.req.level or 0,
		item_type = item_type_of(item),
		enchants = rolled_lines(item.enchantModLines),
		runes = rolled_lines(item.runeModLines),
		implicits = rolled_lines(item.implicitModLines),
		explicits = rolled_lines(item.explicitModLines),
		same_kind_bases = same_kind_bases(item),
		sub_type = item.base and item.base.subType or dkjson.null,
	}
end

local function handle(line)
	local request = dkjson.decode(line)
	if type(request) ~= "table" or type(request.xml) ~= "string" then
		return { error = "request needs an xml string" }
	end
	local resist_penalty = request.resist_penalty
	if resist_penalty ~= nil and type(resist_penalty) ~= "number" then
		return { error = "resist_penalty must be a number" }
	end
	if type(request.slot) == "string" then
		local ok, result = pcall(slot_item_of, request.xml, request.slot)
		return ok and { slot_item = result } or { error = tostring(result) }
	end
	if type(request.item) == "string" then
		local ok, result = pcall(trial_of, request.xml, request.item, resist_penalty)
		if ok and result == nil then
			return "unreadable_item"
		end
		return ok and { trial = result } or { error = tostring(result) }
	end
	local ok, result = pcall(stats_of, request.xml, resist_penalty)
	if not ok then
		return { error = tostring(result) }
	end
	return { stats = result }
end

if not build then
	reply({ error = "PoB did not start: " .. plain(__mainObject__.promptMsg) })
	return
end
reply("ready")
for line in io.stdin:lines() do
	reply(handle(line))
end
