local function top_roll(text)
	return (text:gsub("%((%-?[%d%.]+)%-(%-?[%d%.]+)%)", "%2"))
end

-- A rune like "Can roll Marksman modifiers" opens mods the base alone cannot roll.
local function rune_tags(item)
	local base_type, specific_type = item:GetSocketedAugmentTypes()
	local opened = data.runeInfluences[specific_type] or data.runeInfluences[base_type] or {}
	local tags = {}
	for _, tag in ipairs(opened) do
		tags[tag] = true
	end
	return tags
end

local function best_tiers(item)
	local tags = rune_tags(item)
	local best = {}
	for _, mod in pairs(item.affixes or {}) do
		local affix = mod.type == "Prefix" or mod.type == "Suffix"
		if affix and item:GetModSpawnWeight(mod, tags) > 0 then
			-- One group can hold opposites, like faster and slower leech.
			local wording = mod.group .. top_roll(table.concat(mod, "\n")):gsub("[%d%.]+", "#")
			local held = best[wording]
			if not held or mod.level > held.level then
				best[wording] = mod
			end
		end
	end
	return best
end

return function(item)
	local lines = setmetatable({}, { __jsontype = "array" })
	if not item.base then
		return lines
	end
	local listed = {}
	for _, mod in pairs(best_tiers(item)) do
		for _, text in ipairs(mod) do
			local line = top_roll(text)
			if not listed[line] then
				listed[line] = true
				lines[#lines + 1] = line
			end
		end
	end
	table.sort(lines)
	return lines
end
