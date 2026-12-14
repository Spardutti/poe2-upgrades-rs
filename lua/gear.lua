local slot_names = {
	"Weapon 1", "Weapon 2", "Weapon 1 Swap", "Weapon 2 Swap", "Helmet", "Body Armour", "Gloves", "Boots",
	"Amulet", "Ring 1", "Ring 2", "Belt", "Flask 1", "Flask 2", "Charm 1", "Charm 2", "Charm 3",
}

return function(items_tab, slot_item, charm_limit)
	items_tab:UpdateSockets()
	local gear = {}
	for _, name in ipairs(slot_names) do
		if items_tab.slots[name] then
			local charm = tonumber(name:match("^Charm (%d)$"))
			gear[#gear + 1] = { slot = name, item = slot_item(items_tab, name), locked = charm ~= nil and charm > charm_limit }
		end
	end
	for _, node_id in ipairs(items_tab.activeSocketList) do
		local name = "Jewel " .. node_id
		gear[#gear + 1] = { slot = name, item = slot_item(items_tab, name), locked = false }
	end
	return gear
end
