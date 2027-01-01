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
local slot_item, describe_item = dofile(lua_dir .. "slot_item.lua")(dkjson, same_kind_bases)
local plain_item = dofile(lua_dir .. "plain_item.lua")
local gear_of = dofile(lua_dir .. "gear.lua")
local slot_mods = dofile(lua_dir .. "slot_mods.lua")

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
local function slots_for(items_tab, item, in_use)
	local names = {}
	for name, slot in pairs(items_tab.slots) do
		if items_tab:IsItemValidForSlot(item, name) and not slot.inactive
			and (not slot.weaponSet or in_use(slot.weaponSet))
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
	for _, name in ipairs(slots_for(items_tab, item, function(set) return set == weapon_set end)) do
		local current = items_tab.items[items_tab.slots[name].selItemId]
		slots[#slots + 1] = {
			slot = name,
			replacing = current and current.name or dkjson.null,
			stats = stats_from(calc({ repSlotName = name, repItem = item })),
		}
	end
	return { before = before, slots = slots, fits = slots_for(items_tab, item, function() return true end) }
end

local function slot_item_of(xml, slot)
	stats_of(xml)
	return slot_item(__mainObject__.main.modes["BUILD"].itemsTab, slot)
end

local function plain_item_of(xml, slot)
	stats_of(xml)
	local build = __mainObject__.main.modes["BUILD"]
	local item = plain_item(slot, build.characterLevel, build.calcsTab.mainOutput)
	return item and describe_item(item, build.characterLevel) or dkjson.null
end

local function gear(xml)
	stats_of(xml)
	local build = __mainObject__.main.modes["BUILD"]
	return gear_of(build.itemsTab, slot_item, build.calcsTab.mainOutput.CharmLimit or 0)
end

local function mods_reply(item_text)
	local ok, result = pcall(function() return slot_mods(new("Item"):Item(item_text)) end)
	return ok and { slot_mods = result } or { error = tostring(result) }
end

local function handle(line)
	local request = dkjson.decode(line)
	if type(request) == "table" and type(request.mods_for) == "string" then return mods_reply(request.mods_for) end
	if type(request) ~= "table" or type(request.xml) ~= "string" then
		return { error = "request needs an xml string" }
	end
	local resist_penalty = request.resist_penalty
	if resist_penalty ~= nil and type(resist_penalty) ~= "number" then
		return { error = "resist_penalty must be a number" }
	end
	if request.gear == true then
		local ok, result = pcall(gear, request.xml)
		return ok and { gear = result } or { error = tostring(result) }
	end
	if type(request.slot) == "string" then
		local ok, result = pcall(request.plain and plain_item_of or slot_item_of, request.xml, request.slot)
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
