-- One badge however many Equip Cards, from both sides, and the wiring to
-- them; an equip that bars attacks; the monster taken with all of them on.
scenario {
  name = "equip_badges",
  desc = "six Equip Cards on one monster, then it is taken", 
  p0 = { hand = { "Black Pendant","Axe of Despair","Malevolent Nuzzler","Horn of the Unicorn","Sword of Dark Destruction" }, monsters = { { 46986414, zone = 2 }, {"Summoned Skull",zone=0},{"Sangan","def",zone=4} } },
  p1 = { hand = { "Paralyzing Potion","Paralyzing Potion","Axe of Despair","Change of Heart","Yami" }, monsters = { { "Celtic Guardian", zone = 0 },{"Summoned Skull",zone=3} } } }
local function during(name, times) local at=0 for _,t in ipairs(times) do shot(name.." "..t,{settle=false,ms=t-at}) at=t end end
for _,n in ipairs{"Axe of Despair","Malevolent Nuzzler","Horn of the Unicorn","Sword of Dark Destruction","Black Pendant"} do activate(n,{mon(0,2)}) pass_until(0,"Idle") end
shot("mine",{hover=mon(0,2)})
end_turn() phase("Main1")
settle()
for i,m in ipairs{mon(0,0),mon(0,2)} do
activate("Paralyzing Potion",{m})
during("potion"..i,{2250,2600})
pass_until(1,"Idle") end
activate("Axe of Despair",{mon(1,3)}) during("theirs",{2100,2700}) pass_until(1,"Idle")
activate("Yami") during("yami",{2000,2600}) pass_until(1,"Idle")
shot("both",{hover=mon(0,2)})
shot("card",{hover=st(1,2)})
activate("Change of Heart",{mon(0,2)}) during("steal",{2350,2700}) pass_until(1,"Idle")
shot "stolen"
