scenario {
  name = "A battle is one clash: the slam, the monster breaking, the damage",
  desc = "Mid-effect pictures of the attacker drawn back, the hit, the pieces and the end.",
  turn = 2,
  phase = "Battle",
  p0 = { monsters = { { "Gemini Elf", zone = 1 }, { "Flame Swordsman", zone = 3 } } },
  p1 = { monsters = { { "Celtic Guardian", zone = 1 }, { "Giant Soldier of Stone", "def", zone = 2 } } },
}
attack(1, 1)
expect_event { name = "Battled", atk = 1900, against = 1400, defense = false }
expect_event { name = "LpChanged", player = 1, delta = -500, battle = true }
expect_event { name = "Destroyed", card = "Celtic Guardian", battle = true }
shot("drawn back", { settle = false, ms = 350 })
shot("hit", { settle = false, ms = 250 })
shot("broken", { settle = false, ms = 250 })
shot "after"
-- A wall: nothing destroyed, still a battle.
attack(3, 2)
expect_event { name = "Battled", atk = 1800, against = 2000, defense = true }
shot("held", { settle = false, ms = 700 })
expect_lp(7800, 7500)
