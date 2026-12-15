return function(out)
	return {
		combined_dps = out.CombinedDPS or 0,
		life = out.Life or 0,
		energy_shield = out.EnergyShield or 0,
		fire_res = out.FireResist or 0,
		cold_res = out.ColdResist or 0,
		lightning_res = out.LightningResist or 0,
		chaos_res = out.ChaosResist or 0,
		total_ehp = out.TotalEHP or 0,
		spirit = out.Spirit or 0,
		spirit_unreserved = out.SpiritUnreserved or 0,
		missing_fire_res = out.MissingFireResist or 0,
		missing_cold_res = out.MissingColdResist or 0,
		missing_lightning_res = out.MissingLightningResist or 0,
		missing_chaos_res = out.MissingChaosResist or 0,
		chaos_immune = out.ChaosInoculation == true,
		attributes = {
			str = out.Str or 0,
			dex = out.Dex or 0,
			int = out.Int or 0,
			req_str = out.ReqStr or 0,
			req_dex = out.ReqDex or 0,
			req_int = out.ReqInt or 0,
		},
	}
end
