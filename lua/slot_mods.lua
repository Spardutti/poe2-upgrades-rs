local function top_roll(text)
	return (text:gsub("%((%-?[%d%.]+)%-(%-?[%d%.]+)%)", "%2"))
end

local function best_tiers(item)
	local best = {}
	for _, mod in pairs(item.affixes or {}) do
		local affix = mod.type == "Prefix" or mod.type == "Suffix"
		if affix and #mod == 1 and item:GetModSpawnWeight(mod) > 0 then
			local held = best[mod.group]
			if not held or mod.level > held.level then
				best[mod.group] = mod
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
	for _, mod in pairs(best_tiers(item)) do
		lines[#lines + 1] = top_roll(mod[1])
	end
	table.sort(lines)
	return lines
end
