scenario {
  name = "An Equip Spell goes to the GY when its monster is destroyed",
  p0 = { hand = { "Legendary Sword", "Dark Hole" }, monsters = { { "Celtic Guardian" } } },
}
activate("Legendary Sword", { mon(0, 0) })
pass_until(0, "Idle")
expect_eq(card(mon(0, 0)).atk, 1700, "Celtic Guardian's ATK with the sword")
shot "equipped"
activate "Dark Hole"
pass_until(0, "Idle")
shot "after Dark Hole"
expect(grave(0):has "Celtic Guardian", "the monster was destroyed")
expect(grave(0):has "Legendary Sword", "its Equip Spell followed it")
for z = 0, 4 do
  expect_card(st(0, z), nil, "spell/trap zone " .. z)
end
