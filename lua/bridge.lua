-- Runs from PoB's src dir. Reads one {"xml": ...} line per build, writes one JSON reply line.
-- stdout carries replies only, so PoB's own print() and io.write go to stderr.
local replies = io.stdout
io.output(io.stderr)
function print(...)
	local parts = {}
	for i = 1, select("#", ...) do
		parts[i] = tostring((select(i, ...)))
	end
	io.stderr:write(table.concat(parts, "\t"), "\n")
end

dofile("HeadlessWrapper.lua")
local dkjson = require("dkjson")

local function reply(value)
	replies:write(dkjson.encode(value), "\n")
	replies:flush()
end

local function stats_of(xml)
	loadBuildFromXML(xml)
	local out = build.calcsTab.mainOutput
	return {
		combined_dps = out.CombinedDPS or 0,
		life = out.Life or 0,
		fire_res = out.FireResist or 0,
		cold_res = out.ColdResist or 0,
		lightning_res = out.LightningResist or 0,
		chaos_res = out.ChaosResist or 0,
	}
end

local function handle(line)
	local request = dkjson.decode(line)
	if type(request) ~= "table" or type(request.xml) ~= "string" then
		return { error = "request needs an xml string" }
	end
	local ok, result = pcall(stats_of, request.xml)
	if not ok then
		return { error = tostring(result) }
	end
	return { stats = result }
end

if not build then
	reply({ error = "PoB did not start: " .. tostring(__mainObject__.promptMsg) })
	return
end
reply("ready")
for line in io.stdin:lines() do
	reply(handle(line))
end
