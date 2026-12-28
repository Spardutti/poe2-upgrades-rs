local type_of_slot = {
	Helmet = "Helmet", ["Body Armour"] = "Body Armour", Gloves = "Gloves", Boots = "Boots",
	Amulet = "Amulet", ["Ring 1"] = "Ring", ["Ring 2"] = "Ring", Belt = "Belt",
}

local function wearable(base, level, stats)
	local req, tags = base.req or {}, base.tags or {}
	local loses_mods = base.implicit and base.implicit:match("%-%d+ %a+ Modifiers? allowed")
	return not (loses_mods or base.hidden or tags.not_for_sale or tags.runeforged) and (req.level or 0) <= level
		and (req.str or 0) <= (stats.Str or 0) and (req.dex or 0) <= (stats.Dex or 0) and (req.int or 0) <= (stats.Int or 0)
end

local function main_defence(stats)
	local best, most = nil, 0
	for name, amount in pairs({ Armour = stats.Armour, Evasion = stats.Evasion, ["Energy Shield"] = stats.EnergyShield }) do
		if amount > most then
			best, most = name, amount
		end
	end
	return best
end

local function better(a, b, defence)
	if (a.subType == defence) ~= (b.subType == defence) then
		return a.subType == defence
	end
	local a_level, b_level = a.req and a.req.level or 0, b.req and b.req.level or 0
	if a_level ~= b_level then
		return a_level > b_level
	end
	return a.name < b.name
end

local function best_base(item_type, level, stats)
	local best, defence = nil, main_defence(stats)
	for _, base in pairs(data.itemBases) do
		if base.type == item_type and wearable(base, level, stats) and (not best or better(base, best, defence)) then
			best = base
		end
	end
	return best and best.name
end

return function(slot, level, stats)
	-- A Diamond carries every jewel colour's tag, so it can roll what any jewel can.
	local name = slot:match("^Jewel %d+$") and "Diamond" or best_base(type_of_slot[slot], level, stats)
	return name and new("Item"):Item("Rarity: Rare\nUpgrade Search\n" .. name)
end
