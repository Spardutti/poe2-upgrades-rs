local function same_kind(a, b)
	local a_buckler = a.tags and a.tags.buckler or false
	local b_buckler = b.tags and b.tags.buckler or false
	return a.type == b.type and a.subType == b.subType and a_buckler == b_buckler
end

-- Bases the same item type and subtype, so a lower one can stand in for a base above your level.
return function(item)
	local bases, seen = setmetatable({}, { __jsontype = "array" }), {}
	local own = item.base
	for _, base in pairs(own and data.itemBases or {}) do
		local for_sale = not (base.tags and base.tags.not_for_sale)
		if for_sale and not base.hidden and not seen[base.name] and same_kind(base, own) then
			seen[base.name] = true
			bases[#bases + 1] = { name = base.name, level = base.req and base.req.level or 0 }
		end
	end
	table.sort(bases, function(a, b)
		if a.level ~= b.level then
			return a.level < b.level
		end
		return a.name < b.name
	end)
	return bases
end
