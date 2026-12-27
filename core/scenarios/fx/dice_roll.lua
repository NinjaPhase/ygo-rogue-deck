scenario {
  name = "Graceful Dice and Skull Dice: the die tumbles, lands, then the ATK/DEF change",
  desc = "Pictures through the roll: the die in the air, landed with its label, and the field after.",
  p0 = {
    hand = { "Graceful Dice" },
    monsters = { { "Celtic Guardian" }, { "Mystical Elf", "def" } },
    spell_traps = { { "Skull Dice" } },
  },
  p1 = { monsters = { { "Blue-Eyes White Dragon" }, { "Silver Fang" } } },
}
shot "before"
activate "Graceful Dice"
-- Our own window to chain Skull Dice: passing it resolves the chain.
pass()
expect_event { name = "DiceRolled", player = 0 }
-- The die lands about 1 s in: the ATK/DEF keep their old figures till then.
shot("graceful tumbling", { settle = false, ms = 100 })
shot("graceful bouncing", { settle = false, ms = 550 })
shot("graceful landed", { settle = false, ms = 450 })
shot("graceful chips", { settle = false, ms = 400 })
shot "boosted"
activate(st(0, 0))
expect_event { name = "DiceRolled", player = 0 }
shot("skull landed", { settle = false, ms = 1250 })
shot "lowered"
