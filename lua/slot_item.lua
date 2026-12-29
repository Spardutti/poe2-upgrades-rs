return function(dkjson, same_kind_bases)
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

	-- The tooltip's own numbers: local mods and quality applied, the per-level part at the character's level.
	local function defences_of(item, level)
		return {
			armour = item:GetArmourDataValue("Armour", level),
			evasion = item:GetArmourDataValue("Evasion", level),
			energy_shield = item:GetArmourDataValue("EnergyShield", level),
		}
	end

	local function requirements_of(item)
		local req = item.requirements or {}
		return { level = req.level or 0, str = req.strMod or 0, dex = req.dexMod or 0, int = req.intMod or 0 }
	end

	local function describe(item, level)
		return {
			rarity = item.rarity,
			name = item.title or item.name,
			base = item.baseName,
			base_level = item.base and item.base.req and item.base.req.level or 0,
			item_type = item_type_of(item),
			enchants = rolled_lines(item.enchantModLines),
			runes = rolled_lines(item.runeModLines),
			sockets = item.itemSocketCount or 0,
			implicits = rolled_lines(item.implicitModLines),
			explicits = rolled_lines(item.explicitModLines),
			same_kind_bases = same_kind_bases(item),
			sub_type = item.base and item.base.subType or dkjson.null,
			item_level = item.itemLevel or dkjson.null,
			defences = defences_of(item, level),
			requirements = requirements_of(item),
		}
	end

	local function worn(items_tab, slot)
		local slot_control = items_tab.slots[slot]
		if not slot_control then
			error("the build has no slot named " .. slot, 0)
		end
		local item = items_tab.items[slot_control.selItemId]
		if not item then
			return dkjson.null
		end
		return describe(item, items_tab.build.characterLevel)
	end

	return worn, describe
end
