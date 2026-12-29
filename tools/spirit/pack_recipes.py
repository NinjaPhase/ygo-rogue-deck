"""What each half of a Spirit Mode pack is about: read by make_packs.py.

Edit here while packs are a draft. See docs/spirit/PACKS.md.
"""

# Type halves: every Main and Extra Deck monster not claimed by an archetype
# has its home in one of these. id, name, two types, the attributes and words
# that draw a card here rather than to another half of its type.
TYPES = [
    ("magical_sword", "Magical Sword", ("warrior", "spellcaster"), ("light",), r"magic|spell|sword|knight|swordsman|luster|equip"),
    ("armored_undead", "Armored Undead", ("warrior", "zombie"), ("dark",), r"zombie|graveyard|\bgy\b|skull|undead|ghost|bone|curse|samurai|armor|dark"),
    ("dragon_riders", "Dragon Riders", ("warrior", "dragon"), ("wind", "fire"), r"dragon|gaia|rider|buster|slayer|flame|lance|horse"),
    ("warpath", "Warpath", ("warrior", "beast-warrior"), ("earth",), r"axe|beast|battle|raider|orc|ogre|ox|garooz|fist|karate|cannot be destroyed by battle"),
    ("iron_legion", "Iron Legion", ("warrior", "machine"), ("earth", "light"), r"machine|steel|iron|gear|robot|soldier|command|token|army|unit|metal"),
    ("holy_crusade", "Holy Crusade", ("warrior", "fairy"), ("light",), r"fairy|angel|holy|light|life points|\blp\b|sanctuary|maiden|princess|shining|banish|remove"),
    ("grave_pact", "Grave Pact", ("fiend", "zombie"), ("dark",), r"graveyard|\bgy\b|zombie|undead|death|grave|vampire|skull|soul|ghost"),
    ("forbidden_arts", "Forbidden Arts", ("fiend", "spellcaster"), ("dark",), r"dark|illusion|ritual|mask|curse|necro|witch|summoned|eye|discard"),
    ("infernal_engine", "Infernal Engine", ("fiend", "machine"), ("dark", "fire"), r"destroy|damage|machine|cannon|engine|bomb|giant|trap|gear|blast"),
    ("fallen_grace", "Fallen Grace", ("fiend", "fairy"), ("dark", "light"), r"fairy|angel|life points|\blp\b|dark|light|judge|fallen|temple|nightmare|hand"),
    ("savage_nightmare", "Savage Nightmare", ("fiend", "beast"), ("earth", "dark"), r"beast|wolf|cat|claw|fang|wild|nightmare|goblin|ryu|attack position|hunter"),
    ("creeping_dread", "Creeping Dread", ("fiend", "insect"), ("dark", "wind"), r"insect|bug|worm|parasite|poison|virus|control|spider|larva|flip"),
    ("dragon_sorcery", "Dragon Sorcery", ("spellcaster", "dragon"), ("light", "dark"), r"dragon|lord of|spell|magic|chaos|sorcer|crystal|luster"),
    ("witchs_garden", "Witch's Garden", ("spellcaster", "plant"), ("wind", "earth"), r"plant|flower|witch|fairy tale|lady|forest|garden|life points|mandragola|apprentice"),
    ("rune_stones", "Rune Stones", ("spellcaster", "rock"), ("earth",), r"rock|stone|rune|ancient|tomb|guardian|pharaoh|egypt|flip|hieroglyph|library"),
    ("live_wire", "Live Wire", ("machine", "thunder"), ("light",), r"thunder|electr|battery|wire|robot|laser|mega|lightning|spark"),
    ("magma_core", "Magma Core", ("rock", "pyro"), ("fire", "earth"), r"fire|flame|lava|volcan|magma|damage|burn|golem|solar"),
    ("primeval", "Primeval", ("dinosaur", "reptile"), ("earth",), r"dino|sauro|reptile|snake|lizard|fang|poison"),
    ("deep_forest", "Deep Forest", ("beast", "plant"), ("earth",), r"plant|forest|tree|nimble|koala|kangaroo|squirrel|wood|token|berserk"),
    ("fang_and_feather", "Fang & Feather", ("beast", "winged"), ("wind", "earth"), r"wing|bird|feather|sky|hawk|lion|tiger|hand|return"),
    ("sky_lords", "Sky Lords", ("dragon", "winged"), ("wind",), r"wind|sky|wing|bird|storm|armed|return|dragon|gust"),
    ("sunken_city", "Sunken City", ("aqua", "fish"), ("water",), r"umi|ocean|sea|fish|legendary|mermaid|atlantis|direct"),
    ("ironclads", "Ironclads", ("aqua", "machine"), ("water",), r"ice|frog|submarine|amphibi|bugroth|robot|cannon|turtle|ship|torpedo|level 3|penguin"),
    ("swamp_things", "Swamp Things", ("aqua", "insect"), ("water", "earth"), r"swamp|slime|worm|toad|bog|jelly|poison|frog|germ|parasite|token"),
]
# Eleven Sea Serpents are too few for a half: they swim with the Fish.
RACE_AS = {"sea serpent": "fish", "divine-beast": None}

# Spell and Trap halves: homes of every Spell and Trap no other half claims.
# id, name, kind, points by subtype, points by words in the text.
SPELL_TRAP = [
    ("armory", "Armory", "spell", {"equip": 8}, [(r"\bequip", 2)]),
    ("lay_of_the_land", "Lay of the Land", "spell", {"field": 8, "continuous": 5}, [(r"field spell|as long as|standby phase|each turn", 1)]),
    ("lost_knowledge", "Lost Knowledge", "spell", {"quickplay": -1}, [(r"\bdraw|add (it|1|2|that|them|up)|from your deck|to your hand|excavate|look at", 3), (r"from (your|either|the|a) .{0,14}(graveyard|\bgy\b)|special summon|shuffle", 2)]),
    ("scorched_earth", "Scorched Earth", "spell", {}, [(r"destroy", 3), (r"inflict|damage", 3), (r"discard|banish|remove", 1)]),
    ("sleight_of_hand", "Sleight of Hand", "spell", {"quickplay": 4}, [(r"control|position|face-down|switch|tribute|token", 2), (r"gain .{0,12}(lp|life points)|cannot attack|until the end|this turn", 2)]),
    ("ambush", "Ambush", "trap", {"": 1, "continuous": -4}, [(r"attack(s|ing)?\b|battle", 2), (r"destroy", 2), (r"\bgains?\b.{0,16}atk|loses?\b.{0,16}atk", 1)]),
    ("veto", "Veto", "trap", {"counter": 8}, [(r"negate", 3), (r"cannot (be )?(activate|summon|special)|no .{0,20}can|return .{0,40}hand|discard", 2)]),
    ("slow_burn", "Slow Burn", "trap", {}, [(r"damage", 3), (r"\blp\b|life points", 2), (r"\bdraw", 2), (r"coin|die\b|dice", 1)]),
    ("haunted_ground", "Haunted Ground", "trap", {"continuous": 4}, [(r"graveyard|\bgy\b|banish|remove(d)? from play", 2), (r"special summon|tribute|token|control", 2)]),
]

ABOUT = {
    "armory": "Equip Spells", "lay_of_the_land": "Field and Continuous Spells", "lost_knowledge": "Drawing, searching and bringing back",
    "scorched_earth": "Destruction and damage", "sleight_of_hand": "Quick-Play Spells, control and battle positions",
    "ambush": "Traps for attackers", "veto": "Counter Traps, negating and forbidding", "slow_burn": "Damage, LP and draws", "haunted_ground": "Continuous Traps, the GY and what comes back from it",
}
# Support that hurts its own Type: never counted as that Type's support.
AGAINST = {"Dragon Capture Jar", "Exile of the Wicked", "Warrior Elimination", "Eradicating Aerosol", "Acid Rain", "Last Day of Witch", "Eternal Drought", "Fish Depth Charge", "Breath of Light", "Eternal Rest", "Cold Wave", "Non-Spellcasting Area", "Gravedigger Ghoul"}
# The second picture of a card already here (Arkana's Dark Magician).
SAME_CARD = {36996508}
# A Duel Spirit starts a run with two pure packs of its own and these two,
# each with a random second half; pure too for those in PURE_START, the two
# that are open from the first. To try others: docs/spirit/starting_packs.html.
PURE_START = {"command_knight", "baby_dragon"}
START = {
    "command_knight": ("warpath", "dragon_riders"),  # Dragons to ride: what unlocks Gaia
    "baby_dragon": ("red_eyes_black_dragon", "high_roller"),
    "dark_magician": ("magical_sword", "dragon_sorcery"),
    "blue_eyes_white_dragon": ("sky_lords", "melting_pot"),  # Fusions: Blue-Eyes Ultimate Dragon
    "red_eyes_black_dragon": ("sky_lords", "special_talents"),
    "gaia_the_dragon_champion": ("dragon_riders", "melting_pot"),  # Fusions: Gaia itself
    "curse_of_dragon": ("dragon_sorcery", "sky_lords"),
    "vampire_lord": ("grave_pact", "thieves_den"),  # milling and theft
    "skull_servant": ("armored_undead", "grave_pact"),
    "pumpking_the_king_of_ghosts": ("grave_pact", "deep_forest"),  # Zombies, and the Plants that fall for them
}
# What each started with before these packs, to compare with on that page.
BEFORE = {
    "command_knight": ["COMMAND-KNIGHT"] * 2 + ["LOD"] * 2,
    "baby_dragon": ["MOKUBA-KAIBA"] * 2 + ["MRD"] * 2,
    "dark_magician": ["ARKANA"] * 2 + ["MFC"] * 2,
    "blue_eyes_white_dragon": ["SETO-KAIBA"] * 2 + ["LOB"] * 2,
    "red_eyes_black_dragon": ["MOKUBA-KAIBA"] * 2 + ["SOD"] * 2,
    "gaia_the_dragon_champion": ["JOEY-WHEELER"] * 2 + ["LOD"] * 2,
    "curse_of_dragon": ["REBECCA-HAWKINS"] * 2 + ["LOD"] * 2,
    "vampire_lord": ["BONZ"] * 2 + ["NIGHTMARE-LEGION"] * 2,
    "skull_servant": ["BONZ"] * 2 + ["ODION"] * 2,
    "pumpking_the_king_of_ghosts": ["BONZ"] * 2 + ["SAVAGE-WILDS"] * 2,
}
# Monsters whose home is this two-Type half, whatever their text says.
HOME = {"Breaker the Magical Warrior": "magical_sword"}  # its cover
# Pack 2 in the shop after a Duel (docs/spirit/PACKS.md, "In the shop").
SHOP = {
    "follow": [40, 37, 34, 31, 29, 26, 23, 20],  # about 30%, there but not obvious: % that it follows the Deck, after Duel 1 to 8; else any half
    "power": 3,  # higher: the best-fitting halves come up more
    "most": 35,  # % at most for one half, so a focused Deck still sees others
    "own": 1.5,  # a Deck card in the half's own 60, shared out among the halves that hold it
}
# What a card says about its Deck, and how loudly. `dull`: Normal Monsters and
# ordinary Spells and Traps, which every Deck has.
TAGS = {"race": 1.0, "attr": 0.5, "kind": 0.6, "sub": 0.8, "lv": 2.5, "toon": 2.5}
DULL = 0.25
LOOSE = 0.4  # its Type or Attribute, for an archetype's half: it is about its own cards
DULL_TAGS = {"kind:spell", "kind:trap", "sub:normal spell", "sub:normal trap", "sub:normal"}
# The card on each half's wrapper: always in its shared 30, so a hybrid that
# shows it holds it. A Duel Spirit's is the Spirit.
COVER = {
    "toon_kingdom": "Blue-Eyes Toon Dragon",
    "necrovalley": "Gravekeeper's Chief",
    "amazoness": "Amazoness Swords Woman",
    "hunting_ground": "Cyber Harpie Lady",
    "chessboard": "Summoned Skull",
    "level_up": "Silent Swordsman LV5",
    "another_way_to_win": "Exodia Necross",
    "assembly_line": "X-Head Cannon",
    "high_roller": "Time Wizard",
    "thieves_den": "Don Zaloog",
    "twilight": "Black Luster Soldier - Envoy of the Beginning",
    "wildfire": "Thestalos the Firestorm Monarch",
    "deep_blue": "Mobius the Frost Monarch",
    "gale": "Raiza the Storm Monarch",
    "bedrock": "Granmarg the Rock Monarch",
    "face_down": "Man-Eater Bug",
    "plain_and_simple": "Gemini Elf",
    "special_talents": "Jinzo",
    "moonlit_rite": "Magician of Black Chaos",
    "melting_pot": "Chimera the Flying Mythical Beast",
    "magical_sword": "Breaker the Magical Warrior",
    "armored_undead": "Armored Zombie",
    "dragon_riders": "Swift Gaia the Fierce Knight",
    "warpath": "Panther Warrior",
    "iron_legion": "Perfect Machine King",
    "holy_crusade": "Guardian Angel Joan",
    "grave_pact": "Spirit Reaper",
    "forbidden_arts": "Dark Ruler Ha Des",
    "infernal_engine": "Cannon Soldier",
    "fallen_grace": "Airknight Parshath",
    "savage_nightmare": "Berfomet",
    "creeping_dread": "La Jinn the Mystical Genie of the Lamp",
    "dragon_sorcery": "Chaos Emperor Dragon - Envoy of the End",
    "witchs_garden": "Tytannial, Princess of Camellias",
    "rune_stones": "Guardian Sphinx",
    "live_wire": "Zaborg the Thunder Monarch",
    "magma_core": "Infernal Flame Emperor",
    "primeval": "Black Tyranno",
    "deep_forest": "Berserk Gorilla",
    "fang_and_feather": "Behemoth the King of All Animals",
    "sky_lords": "Spear Dragon",
    "sunken_city": "Kairyu-Shin",
    "ironclads": "Amphibious Bugroth MK-3",
    "swamp_things": "Great Moth",
    "armory": "Axe of Despair",
    "lay_of_the_land": "Mass Driver",
    "lost_knowledge": "Pot of Greed",
    "scorched_earth": "Tribute to the Doomed",
    "sleight_of_hand": "Book of Moon",
    "ambush": "Magical Hats",
    "veto": "Horn of Heaven",
    "slow_burn": "Jar of Greed",
    "haunted_ground": "Nightmare Wheel",
}
# Each wrapper's colour.
COLOR = {
    "toon_kingdom": "#ff6fb5",
    "necrovalley": "#c9a24a",
    "amazoness": "#c8553d",
    "hunting_ground": "#d9468f",
    "chessboard": "#8c1f3f",
    "level_up": "#3f7fff",
    "another_way_to_win": "#d8b13a",
    "assembly_line": "#e3c02f",
    "high_roller": "#f0b429",
    "thieves_den": "#8a6a3c",
    "twilight": "#7d6bd6",
    "wildfire": "#ff4a1c",
    "deep_blue": "#1f6fe0",
    "gale": "#3fc98a",
    "bedrock": "#a5703a",
    "face_down": "#6b5a86",
    "plain_and_simple": "#c9a55e",
    "special_talents": "#e07b39",
    "moonlit_rite": "#4f7bd9",
    "melting_pot": "#9b4fd0",
    "magical_sword": "#a45cff",
    "armored_undead": "#5fae3e",
    "dragon_riders": "#2f9fc4",
    "warpath": "#c0392b",
    "iron_legion": "#7f93a8",
    "holy_crusade": "#f2d27a",
    "grave_pact": "#6f9a3a",
    "forbidden_arts": "#7a2fb0",
    "infernal_engine": "#ff6a2b",
    "fallen_grace": "#b58be0",
    "savage_nightmare": "#9c4a2f",
    "creeping_dread": "#8fa82e",
    "dragon_sorcery": "#4b57d8",
    "witchs_garden": "#4fae6b",
    "rune_stones": "#b08a5a",
    "live_wire": "#f5d90a",
    "magma_core": "#e8481c",
    "primeval": "#6d8f2f",
    "deep_forest": "#2f8f3f",
    "fang_and_feather": "#c98a2b",
    "sky_lords": "#4fb3e8",
    "sunken_city": "#1f9fb0",
    "ironclads": "#5b7fa6",
    "swamp_things": "#5c8a4a",
    "armory": "#2fa8a0",
    "lay_of_the_land": "#3f8fd0",
    "lost_knowledge": "#2fbf71",
    "scorched_earth": "#f2581f",
    "sleight_of_hand": "#24b38a",
    "ambush": "#b0307a",
    "veto": "#4a6cf0",
    "slow_burn": "#d1486b",
    "haunted_ground": "#6a4fa3",
    "command_knight": "#e8b23a",
    "baby_dragon": "#f08a3c",
    "dark_magician": "#8a4fe0",
    "blue_eyes_white_dragon": "#5fb4f5",
    "red_eyes_black_dragon": "#e0342b",
    "gaia_the_dragon_champion": "#3f66d9",
    "curse_of_dragon": "#d9b52e",
    "skull_servant": "#8f8f6a",
    "vampire_lord": "#a3123a",
    "pumpking_the_king_of_ghosts": "#e8872b",
}
# Covers that must fit inside the wrapper whole: a face is at the edge.
WHOLE = {"creeping_dread", "dragon_sorcery", "face_down", "ironclads", "slow_burn", "sunken_city", "toon_kingdom", "warpath"}
# Cards these packs give with another picture: its art key, the file
# assets/img/cards_cropped/<id>_<key>.jpg (YGOPRODeck's 83764719, 84257640, 81480461).
ART = {83764718: "TCG", 84257639: "TCG", 81480460: "TCG"}  # Monster Reborn, Dian Keto, Barrel Dragon

# Duel Spirits whose packs don't hold the Spirit's own card: another copy is too
# strong. Other packs may still give it.
NOT_OWN = {"command_knight"}
# A Rare or better card that is why you pick the Spirit (its own card, or one in
# SECRET) is drawn this much more often than its half's other named cards.
CHASE = 4
# Cards a half holds as Secret Rares, whatever their rarity elsewhere.
SECRET = {"blue_eyes_white_dragon": ["Blue-Eyes White Dragon", "Blue-Eyes Ultimate Dragon", "Polymerization"]}

# On top of its 60 a half has 20 more cards that suit it, which it gives only
# when it comes first: (monsters, Spells, Traps) of them, by kind of half. A
# Spell or Trap half's are mostly monsters: its 60 has none.
MORE = {"spell": (0.8, 0.2, 0), "trap": (0.8, 0, 0.2), "other": (0.7, 0.2, 0.1)}
MORE_MONSTERS = {
    "armory": r"equip|union|\batk\b.{0,20}increase|gains? \d+ atk",
    "lay_of_the_land": r"field spell|continuous spell|umi|while .{0,60}on the field|spell counter|each time",
    "lost_knowledge": r"\bdraw|from your deck|add .{0,60}hand|graveyard|\bgy\b",
    "scorched_earth": r"destroy|damage to your opponent|inflict|discard",
    "sleight_of_hand": r"control|battle position|defense position|face-down|return .{0,40}hand",
    "ambush": r"attack|battle position|cannot be destroyed by battle|flip:",
    "veto": r"negate|cannot (be )?(activate|target|summon)|unaffected|destroy .{0,30}(spell|trap)",
    "slow_burn": r"damage to your opponent|inflict|\bgain .{0,20}(lp|life points)|\bdraw|life points",
    "haunted_ground": r"graveyard|\bgy\b|special summon|standby phase|continuous trap",
}
# Cards that do nothing without every card they name.
NEEDS_ALL = {"Dark Scorpion Combination", "Gate Guardian", "Valkyrion the Magna Warrior"}
# And where the half's own rule says too little to choose them by.
MORE_LIKE = {
    "moonlit_rite": dict(races=["spellcaster", "fiend", "fairy"], words=r"ritual|tribute|\bdraw|add .{0,60}hand"),
    "melting_pot": dict(words=r"fusion|\bdraw|add .{0,60}hand|special summon"),
}

# Archetype halves. `core`: names (or /regex/ on the name) at home here, drawn
# more often. The rest of the 60 is borrowed: `named` first, then the best
# match for `races`, `attrs`, `words`; `mix` is (monsters, Spells, Traps).
# `borrow`: the core has its home elsewhere (Duel Spirits, attributes, ...).
ARCHETYPES = [
    dict(id="toon_kingdom", name="Toon Kingdom", about="Toons, and Pegasus' tricks", core=["/^Toon /", "/Toon Dragon$/", "Manga Ryu-Ran", "Comic Hand"],
         named=["Relinquished", "Black Illusion Ritual", "Thousand-Eyes Restrict", "Thousand-Eyes Idol", "Dark-Eyes Illusionist", "Dragon Piper", "Jigen Bakudan", "Parrot Dragon", "Dark Rabbit", "Bickuribox", "Ryu-Ran", "Crass Clown", "Dream Clown", "Metamorphosis", "Terraforming", "Swords of Revealing Light", "Prohibition", "Magic Drain", "Mystic Box", "Gorgon's Eye", "Red Archery Girl", "Blue-Eyes White Dragon", "Summoned Skull", "Dark Magician Girl", "Cannon Soldier", "Goblin Attack Force", "Gemini Elf", "Masked Sorcerer"],
         races=["spellcaster", "fiend"], words=r"toon|direct|illusion|puppet|clown", mix=(38, 15, 7)),
    dict(id="necrovalley", name="Valley of the Kings", about="Gravekeeper's, and Egypt's tombs", core=["/^Gravekeeper's /", "Necrovalley", "Royal Tribute", "Rite of Spirit", "Charm of Shabti", "An Owl of Luck"],
         named=["Mystical Knight of Jackal", "Des Lacooda", "Guardian Sphinx", "Sphinx Teleia", "Andro Sphinx", "Theinen the Great Sphinx", "Great Dezard", "Fushioh Richie", "Royal Keeper", "Nubian Guard", "Desertapir", "Terraforming", "Pharaoh's Treasure", "Mirage of Nightmare", "Book of Life", "Call of the Mummy", "Royal Magical Library", "Breaker the Magical Warrior", "Nobleman of Crossout", "Judgment of Anubis", "Curse of Anubis", "The First Sarcophagus", "The Second Sarcophagus", "The Third Sarcophagus", "Spirit of the Pharaoh", "A Cat of Ill Omen", "Ordeal of a Traveler", "Pyramid Energy", "Triangle Power", "Embodiment of Apophis", "Swarm of Scarabs", "Swarm of Locusts", "Book of Moon"],
         races=["spellcaster", "rock"], words=r"pharaoh|pyramid|tomb|sphinx|egypt|mummy|anubis|graveyard", mix=(38, 14, 8)),
    dict(id="amazoness", name="Amazoness", about="The Amazoness, and other fighting women", core=["/^Amazoness /", "Dramatic Rescue"],
         named=["Queen's Knight", "D.D. Warrior Lady", "Warrior Lady of the Wasteland", "Command Knight", "Beautiful Headhuntress", "Maha Vailo", "Lady Panther", "Lady Ninja Yae", "Princess of Tsurugi", "Mystical Elf", "Kaminari Attack", "Reinforcement of the Army", "The Warrior Returning Alive", "The A. Forces", "Fairy Meteor Crush", "Axe of Despair", "United We Stand", "Mage Power", "Sword of Deep-Seated", "Staunch Defender", "Hallowed Life Barrier", "Reinforcements", "Rivalry of Warlords", "Magic Cylinder", "Sogen", "Rush Recklessly", "Kishido Spirit"],
         races=["warrior"], attrs=["earth"], words=r"warrior|battle damage|lady|woman", mix=(38, 14, 8)),
    dict(id="hunting_ground", name="Hunting Ground", about="Harpies, and birds of prey", core=["/^Harpie/", "/^Cyber Harpie/", "Harpies' Hunting Ground", "Harpie's Pet Dragon", "Elegant Egotist", "Triangle Ecstasy Spark", "Rising Air Current", "Birdface", "Gust Fan"],
         named=["Slate Warrior", "Flying Kamakiri #1", "Sonic Duck", "Mountain", "Follow Wind", "Electro-Whip", "Cyber Shield", "Silver Bow and Arrow", "Aqua Chorus", "Windstorm of Etaqua", "Mirror Wall", "Shadow of Eyes", "Gust", "Gryphon Wing", "Gryphon's Feather Duster", "Hysteric Fairy", "Dunames Dark Witch", "Amazoness Swords Woman", "Heavy Storm", "Giant Trunade", "Mystical Space Typhoon", "Dust Tornado"],
         races=["winged"], attrs=["wind"], words=r"harpie|winged|wind", mix=(38, 14, 8)),
    dict(id="chessboard", name="The Chessboard", about="Archfiends, and the fiends who serve them", core=["/Archfiend/", "Pandemonium", "Checkmate", "Falling Down", "Battle-Scarred", "Terrorking Salmon", "Summoned Skull"],
         named=["Black Skull Dragon", "Dark Ruler Ha Des", "Lesser Fiend", "Giant Orc", "Second Goblin", "Slate Warrior", "Opticlops", "Dark Jeroid", "Newdoria", "Mad Sword Beast", "Terraforming", "Final Destiny", "Mystic Plasma Zone", "Yami", "Dark Energy", "Bark of Dark Ruler", "The Puppet Magic of Dark Ruler", "A Deal with Dark Ruler", "Sword of Dark Destruction", "Tour of Doom", "Fiend's Hand Mirror", "Fiend Comedian", "Skull Dice", "Graceful Dice", "Dice Re-Roll"],
         races=["fiend"], attrs=["dark"], words=r"archfiend|fiend|pay .{0,12}(lp|life points)", mix=(39, 13, 8)),
    dict(id="level_up", name="Level Up", about="LV monsters that grow", core=["/ LV\\d+$/", "Level Up!", "Level Conversion Lab"],
         named=["Level Limit - Area B", "Gravity Bind", "Swords of Revealing Light", "Messenger of Peace", "Threatening Roar", "Waboku", "Monster Reincarnation", "Cost Down", "The Law of the Normal", "Masked Dragon", "Shining Angel", "Mystic Tomato", "UFO Turtle", "Flying Kamakiri #1", "Giant Rat", "Mother Grizzly", "Marshmallon", "Spirit Reaper", "Star Boy", "Creature Swap", "Lightning Vortex", "Graceful Charity", "Pot of Greed", "Enemy Controller", "My Body as a Shield", "Nightmare's Steelcage"],
         races=["dragon", "warrior"], words=r"\blevel\b|standby phase|sent? .{0,40}to the (graveyard|gy)", mix=(38, 14, 8)),
    dict(id="another_way_to_win", name="Another Way to Win", about="Exodia, Destiny Board, Final Countdown and the time to finish them", core=["/of the Forbidden One$/", "Exodia the Forbidden One", "Exodia Necross", "Contract with Exodia", "Destiny Board", "/^Spirit Message/", "Final Countdown", "Last Turn"],
         named=["Dark Necrofear", "Sangan", "Witch of the Black Forest", "Emissary of the Afterlife", "Cyber Jar", "Morphing Jar", "Marshmallon", "Spirit Reaper", "Wall of Illusion", "Giant Germ", "Cure Mermaid", "Des Koala", "Pot of Greed", "Graceful Charity", "Upstart Goblin", "Jar of Greed", "Reckless Greed", "Legacy of Yata-Garasu", "Swords of Revealing Light", "Messenger of Peace", "Level Limit - Area B", "Gravity Bind", "Wall of Revealing Light", "Waboku", "Threatening Roar", "Swords of Concealing Light", "Backup Soldier", "Dark Factory of Mass Production", "Heart of the Underdog", "The Dark Door", "Magical Mallet", "Emergency Provisions", "Royal Magical Library", "Skull Archfiend of Lightning", "Mask of Restrict"],
         races=["spellcaster", "fiend"], words=r"\bdraw|cannot (declare an )?attack|flip:|not destroyed by battle", mix=(30, 18, 12)),
    dict(id="assembly_line", name="Assembly Line", about="Union monsters, and what they combine into", core=["~union", "/^X-Head Cannon$/", "/^[XYZ]{2,3}-/", "Heavy Mech Support Platform", "Frontline Base", "Formation Union", "Union Rider", "Union Attack", "Second Goblin", "Giant Orc", "Kiryu", "Dark Blade", "Decayed Commander", "Zombie Tiger"],
         named=["Limiter Removal", "Machine Duplication", "Heavy Slump", "Polymerization", "Enemy Controller", "Shrink", "Ground Collapse", "Cannon Soldier", "Mechanicalchaser", "Machine King", "Perfect Machine King", "Robotic Knight", "Machine Conversion Factory", "7 Completed", "Gear Golem the Moving Fortress", "Metalmorph", "Cyber-Stein", "Return from the Different Dimension", "Dimension Fusion", "Chain Burst", "Sakuretsu Armor", "Ready for Intercepting", "Magical Merchant"],
         races=["machine", "warrior"], attrs=["light"], words=r"union|machine|equip", mix=(40, 13, 7)),
    dict(id="high_roller", name="High Roller", about="Coins and dice", core=["Time Wizard", "Barrel Dragon", "Blowback Dragon", "Gatling Dragon", "Dice Jar", "Sand Gambler", "Gamble", "Second Coin Toss", "Skull Dice", "Graceful Dice", "Dangerous Machine Type-6", "Roulette Barrel", "Fairy Box", "Dice Re-Roll", "Snipe Hunter", "Goddess of Whim", "Jirai Gumo", "Roulette Spider", "Cup of Ace", "Lucky Chance", "Needle Wall", "Reversal Quiz", "Question", "Desert Sunlight", "Dark Master - Zorc", "Abare Ushioni", "Maximum Six", "Sixth Sense", "Ordeal of a Traveler", "Senri Eye", "Ante", "Blind Destruction", "Kiseitai", "Pandemonium Watchbear"],
         named=["Contract with the Dark Master", "Baby Dragon", "Thousand Dragon", "Penalty Game!", "Polymerization", "Reasoning", "Monster Gate", "Archfiend's Oath", "Ancient Telescope", "Ominous Fortunetelling", "Respect Play", "Convulsion of Nature", "Mind Crush", "Ring of Destruction", "Giant Trunade", "Painful Choice", "Morphing Jar", "Morphing Jar #2", "Cyber Jar", "Gambler of Legend"],
         races=["machine", "fiend"], words=r"\bcoin|\bdie\b|dice|roll |guess|call it|declare|random", mix=(34, 14, 12)),
    dict(id="thieves_den", name="Thieves' Den", about="Goblins and Dark Scorpions: hand and Deck theft", core=["/Goblin/", "/Dark Scorpion/", "Don Zaloog", "Mustering of the Dark Scorpions", "/Bandit/", "/Thief/", "/Robber/", "/^Robbin'/"],
         named=["White Magical Hat", "Mystic Tomato", "Delinquent Duo", "The Forceful Sentry", "Confiscation", "Spirit Reaper", "Drop Off", "Masked Sorcerer", "Trap Dustshoot", "Mind Crush", "Reinforcement of the Army", "The Warrior Returning Alive", "Magical Merchant", "Helping Robo for Combat", "Airknight Parshath", "Snatch Steal", "Change of Heart", "Exchange", "Graverobber", "Card Destruction", "D.D. Designator", "Mefist the Infernal General", "Yata-Garasu", "Hino-Kagu-Tsuchi", "Hade-Hane", "Kycoo the Ghost Destroyer", "Mind Haxorz"],
         races=["warrior", "fiend"], attrs=["dark", "earth"], words=r"goblin|scorpion|hand|steal|discard|control", mix=(35, 14, 11)),
    # Attributes: every card here has its home in another half.
    dict(id="twilight", name="Twilight", about="LIGHT and DARK, and the chaos between them", borrow=True, core=["/Envoy of/", "Chaos Sorcerer", "Chaos Necromancer", "Chaos Command Magician", "Chaosrider Gustaph", "Chaos End", "Chaos Greed", "Dedication through Light and Darkness", "Skilled White Magician", "Skilled Dark Magician", "Kaiser Sea Horse", "Double Coston", "Witch Doctor of Chaos", "Beckoning Light", "Light of Judgment", "Luminous Spark", "Mystic Plasma Zone", "The Creator", "Thunder Dragon", "Soul Release", "Dark Core", "Shining Angel", "Mystic Tomato", "Bazoo the Soul-Eater", "Strike Ninja", "D.D. Scout Plane", "Dimension Fusion", "Return from the Different Dimension", "Hoshiningen", "Witch's Apprentice"],
         attrs=["light", "dark"], words=r"\blight\b|\bdark\b.{0,12}monster|banish|remove .{0,30}from play|chaos", mix=(43, 11, 6)),
    dict(id="wildfire", name="Wildfire", about="FIRE", borrow=True, core=["Solar Flare Dragon", "UFO Turtle", "Lava Golem", "Molten Destruction", "Backfire", "Burning Land", "Spirit of Flames", "Inferno", "Thestalos the Firestorm Monarch", "Tyrant Dragon", "Blazing Inpachi", "Great Angus", "Gaia Soul the Combustible Collective", "Ultimate Baseball Kid", "Raging Flame Sprite", "Salamandra", "Burning Spear", "Little Chimera", "Fire Princess", "Firebird", "Fox Fire", "Meteor of Destruction", "Tremendous Fire", "Inferno Tempest", "Blasting the Ruins", "Inferno Hammer", "Final Flame", "Hinotama", "Ookazi"],
         attrs=["fire"], words=r"\bfire\b|damage to your opponent|burn", mix=(43, 11, 6)),
    dict(id="deep_blue", name="Deep Blue", about="WATER", borrow=True, core=["A Legendary Ocean", "Umi", "Umiiruka", "The Legendary Fisherman", "Levia-Dragon - Daedalus", "Ocean Dragon Lord - Neo-Daedalus", "Mother Grizzly", "Mobius the Frost Monarch", "Tornado Wall", "Gravity Bind", "Star Boy", "Cure Mermaid", "Amphibian Beast", "Mermaid Knight", "Abyss Soldier", "Giga Gagagigo", "Gagagigo", "Tribe-Infecting Virus", "Aqua Spirit", "Salvage", "Big Wave Small Wave", "Unshaven Angler", "Hydrogeddon", "Fenrir", "Torrential Tribute", "Maiden of the Aqua", "Forgotten Temple of the Deep", "Spring of Rebirth", "Penguin Soldier", "Water Hazard", "Suijin"],
         attrs=["water"], words=r"\bwater\b|umi", mix=(43, 10, 7)),
    dict(id="gale", name="Gale", about="WIND", borrow=True, core=["Level Up!", "Rising Air Current", "Flying Kamakiri #1", "Silpheed", "Garuda the Wind Spirit", "Zaborg the Thunder Monarch", "Raiza the Storm Monarch", "Harpies' Hunting Ground", "Harpie Lady 1", "Bladefly", "Slate Warrior", "Spear Dragon", "Luster Dragon #2", "Mystical Space Typhoon", "Giant Trunade", "Heavy Storm", "Dust Tornado", "Kazejin", "Windstorm of Etaqua", "Cyber Harpie Lady", "Spirit of the Breeze", "Phoenix Wing Wind Blast", "Armed Dragon LV3", "Armed Dragon LV5", "Armed Dragon LV7", "Roc from the Valley of Haze", "Compulsory Evacuation Device", "Mountain"],
         attrs=["wind"], words=r"\bwind\b|return .{0,40}hand", mix=(43, 10, 7)),
    dict(id="bedrock", name="Bedrock", about="EARTH", borrow=True, core=["Gaia Power", "Giant Rat", "Milus Radiant", "Granmarg the Rock Monarch", "Exarion Universe", "Gigantes", "The Rock Spirit", "Gigobyte", "Injection Fairy Lily", "Berserk Gorilla", "Enraged Battle Ox", "Guardian Sphinx", "Giant Soldier of Stone", "Neo Aqua Madoor", "Big Koala", "Moai Interceptor Cannons", "Medusa Worm", "Hammer Shot", "Canyon", "Stone Statue of the Aztecs", "Earthquake", "Fissure", "Trap Hole", "Bottomless Trap Hole", "Bottomless Shifting Sand", "Earth Chant", "Megarock Dragon", "Criosphinx", "Hieracosphinx", "Golem Sentry", "Wasteland", "Earthshaker"],
         attrs=["earth"], words=r"\bearth\b", mix=(43, 10, 7)),
    # Kinds of monster.
    dict(id="face_down", name="Face-Down", about="Flip monsters, and ways to use them twice", borrow=True, core=["~flip"], core_max=36, never=["Dark Mimic LV1"], named=["Book of Moon", "Book of Taiyou", "Desert Sunlight", "Swords of Revealing Light", "Tsukuyomi", "The Shallow Grave", "Nobleman of Crossout", "Shadow of Eyes", "Ceasefire", "Dark-Piercing Light", "Darkness Approaches", "Guardian Statue", "Medusa Worm", "Swarm of Scarabs", "Swarm of Locusts", "Des Lacooda", "Guardian Sphinx", "Golem Sentry", "Night Assailant", "A Feint Plan", "Nobleman of Extermination", "Light of Intervention", "Creature Swap", "Gravekeeper's Servant"],
         words=r"face-down|flip", mix=(44, 9, 7)),
    dict(id="plain_and_simple", name="Plain & Simple", about="Normal Monsters, and the cards that reward them", borrow=True, core=["Gemini Elf", "Vorse Raider", "Luster Dragon", "Archfiend Soldier", "Mechanicalchaser", "La Jinn the Mystical Genie of the Lamp", "7 Colored Fish", "Insect Knight", "Giant Red Seasnake", "Neo Bug", "Heart of the Underdog", "Non Aggression Area", "Triangle Power", "The Law of the Normal", "Backup Soldier", "Human-Wave Tactics", "Order to Charge", "Dark Factory of Mass Production", "Thunder Crash", "Mokey Mokey", "Mokey Mokey Smackdown", "Mokey Mokey King", "Metalmorph", "Summoned Skull", "Dark Blade", "Blue-Eyes White Dragon", "Dark Magician", "Red-Eyes Black Dragon", "Dungeon Worm", "Slot Machine", "Opticlops", "Kabazauls", "Warrior Dai Grepher", "Skull Mariner", "Hieroglyph Lithograph", "Unity", "Royal Command", "Skill Drain", "Muko"],
         normal=True, words=r"normal monster", mix=(45, 8, 7)),
    dict(id="special_talents", name="Special Talents", about="The effect monsters other packs hide", borrow=True, core=["Sangan", "Witch of the Black Forest", "Breaker the Magical Warrior", "Tribe-Infecting Virus", "Airknight Parshath", "Injection Fairy Lily", "D.D. Warrior Lady", "D.D. Assailant", "Exiled Force", "Magician of Faith", "Morphing Jar", "Cyber Jar", "Man-Eater Bug", "Spirit Reaper", "Sinister Serpent", "Jinzo", "Kycoo the Ghost Destroyer", "Marauding Captain", "Blade Knight", "Asura Priest", "Mobius the Frost Monarch", "Zaborg the Thunder Monarch", "Magical Scientist", "Cannon Soldier", "Gravekeeper's Spy", "Thunder Dragon", "Night Assailant", "Newdoria", "Snipe Hunter", "Wall of Illusion", "Penguin Soldier", "Mystic Tomato", "Shining Angel", "Giant Rat", "UFO Turtle", "Mother Grizzly", "Flying Kamakiri #1", "Legendary Jujitsu Master", "Hiro's Shadow Scout", "Kuriboh", "Cyber-Stein", "Vampire Lord", "Swarm of Locusts", "Reflect Bounder", "Ryu Kokki", "Freed the Matchless General", "Fiber Jar", "Yata-Garasu", "Big Shield Gardna", "Old Vindictive Magician", "Des Koala", "Skilled Dark Magician", "Mad Dog of Darkness", "Chaos Sorcerer", "Injection Fairy Lily", "Berserk Gorilla", "Bazoo the Soul-Eater", "Magical Merchant", "The Creator", "Thestalos the Firestorm Monarch", "Raiza the Storm Monarch", "Abyss Soldier", "Exarion Universe", "Don Zaloog"],
         effect=True, words=r"when this card|once per turn|you can", mix=(60, 0, 0)),
]

# Ritual and Fusion halves are homes too: every Ritual card, and the Fusion
# Monsters whose materials fit best beside them.
RITUAL = dict(id="moonlit_rite", name="Moonlit Rite", about="Every Ritual Monster with its Ritual Spell",
              core=["Manju of the Ten Thousand Hands", "Senju of the Thousand Hands", "Sonic Bird", "Ritual Weapon", "Sinister Serpent"],
              named=["Contract with the Abyss", "Earth Chant", "Monster Reincarnation", "Mystic Box", "Graceful Charity", "Pot of Greed", "Ultimate Offering", "Monster Reborn", "Premature Burial", "Call of the Haunted", "Goblin's Secret Remedy", "Upstart Goblin", "Waboku", "Double Coston", "Kaiser Sea Horse", "Dark Magic Curtain"], words=r"ritual", mix=(27, 26, 7))
FUSION = dict(id="melting_pot", name="Melting Pot", about="Fusion Monsters, their materials and the ways to fuse", fusions=30,
              core=["Polymerization", "Fusion Gate", "Fusion Sage", "De-Fusion", "Re-Fusion", "Metamorphosis", "Cyber-Stein", "Magical Scientist", "King of the Swamp", "Goddess with the Third Eye", "Beastking of the Swamps", "Mystical Sheep #1", "Versago the Destroyer", "The Dark - Hex-Sealed Fusion", "The Earth - Hex-Sealed Fusion", "The Light - Hex-Sealed Fusion", "Fusion Weapon", "Cybernetic Fusion Support", "Summoner of Illusions", "Thousand-Eyes Restrict"],
              named=[], words=r"fusion", mix=(46, 11, 3))

# The staples of every Duel Spirit's half: Spells and Traps any Deck can play,
# to carry a player. Each has all of them.
STAPLES = ["Pot of Greed", "Monster Reincarnation", "Mystical Space Typhoon", "Sakuretsu Armor", "Trap Hole", "Magic Jammer", "Trap Jammer", "Negate Attack", "Threatening Roar", "Dust Tornado"]
# How good such cards are, from 100 down. None but the staples is in a Spirit's
# half by chance, and see TOP.
RATED = {
    "spell": {
        "Pot of Greed": 100, "Raigeki": 98, "Graceful Charity": 97, "Monster Reborn": 96, "Change of Heart": 95, "Harpie's Feather Duster": 95,
        "Snatch Steal": 93, "Delinquent Duo": 92, "Heavy Storm": 91, "Dark Hole": 90, "Mystical Space Typhoon": 88, "Premature Burial": 87,
        "Smashing Ground": 85, "Fissure": 84, "Lightning Vortex": 82, "Hammer Shot": 80, "Brain Control": 80, "Swords of Revealing Light": 78,
        "Nobleman of Crossout": 76, "Book of Moon": 74, "Enemy Controller": 73, "Scapegoat": 71, "Creature Swap": 70, "Shrink": 69, "Giant Trunade": 67,
        "Soul Taker": 65, "Tribute to the Doomed": 63, "Card Destruction": 61, "Offerings to the Doomed": 59, "Shield Crush": 58, "Messenger of Peace": 56,
        "Axe of Despair": 55, "Upstart Goblin": 53, "Monster Reincarnation": 52, "Rush Recklessly": 50, "Mage Power": 49, "Black Pendant": 47,
        "Malevolent Nuzzler": 45, "Magical Mallet": 43, "The Reliable Guardian": 41, "Ekibyo Drakmord": 39, "Share the Pain": 37, "Shield & Sword": 35,
        "Block Attack": 32, "Dian Keto the Cure Master": 30, "Stop Defense": 28, "De-Spell": 26, "Ookazi": 25, "Remove Trap": 23, "Hinotama": 21,
    },
    "trap": {
        "Mirror Force": 97, "Torrential Tribute": 94, "Ring of Destruction": 93, "Solemn Judgment": 91, "Call of the Haunted": 88, "Imperial Order": 86,
        "Sakuretsu Armor": 84, "Bottomless Trap Hole": 82, "Magic Cylinder": 80, "Dust Tornado": 78, "Trap Hole": 76, "Widespread Ruin": 75,
        "Compulsory Evacuation Device": 73, "Raigeki Break": 71, "Phoenix Wing Wind Blast": 69, "Divine Wrath": 67, "Magic Jammer": 65, "Seven Tools of the Bandit": 64,
        "Trap Jammer": 62, "Waboku": 60, "Threatening Roar": 59, "Negate Attack": 57, "Draining Shield": 56, "Gravity Bind": 54, "Magical Arm Shield": 52,
        "Shadow Spell": 51, "Spellbinding Circle": 49, "Kunai with Chain": 47, "Jar of Greed": 45, "Blast with Chain": 43, "Hallowed Life Barrier": 41,
        "Adhesion Trap Hole": 40, "Magical Hats": 38, "Just Desserts": 37, "Enchanted Javelin": 35, "Skull Dice": 33, "Reinforcements": 31, "Nutrient Z": 29,
        "Rope of Life": 27, "Castle Walls": 25, "Solemn Wishes": 24, "Fake Trap": 21,
    },
}
# A card rated TOP or more is kept out of a Spirit's 60 if it is over the
# Spirit's `reach`: lower for each one unlocked later.
TOP = 90

# Duel Spirits. Everything is borrowed. The Spirit's own card comes from its
# starting staples, so it is in here only if `core` names it. On top of the 60
# come 20 plain Normal Monsters, of `races` and `attrs` or as `plain` says, and
# the STAPLES in place of half the 20 more that suit it.
SPIRITS = [
    dict(reach=102, id="command_knight", name="Command Knight", about="Warriors who stand together, their weapons and orders",
         core=["Marauding Captain", "Freed the Matchless General", "Queen's Knight", "King's Knight", "Jack's Knight", "Arcana Knight Joker", "Warrior Lady of the Wasteland", "Freed the Brave Wanderer", "D.D. Warrior Lady", "Mataza the Zapper", "Exiled Force", "Reinforcement of the Army", "The Warrior Returning Alive", "The A. Forces", "Reinforcements", "Assault on GHQ", "United We Stand", "Order to Charge", "Blade Knight", "Don Zaloog", "Goblin Attack Force", "Zombyra the Dark", "Banner of Courage", "Morale Boost", "Rivalry of Warlords", "Sogen", "Armed Samurai - Ben Kei", "Lightning Blade", "Twin Swords of Flashing Light - Tryce", "Royal Command", "Gearfried the Iron Knight", "Supply", "Throwstone Unit", "Big Shield Gardna"], races=["warrior"], words=r"warrior|cannot be attacked|equip", mix=(40, 13, 7)),
    dict(reach=102, id="baby_dragon", name="Baby Dragon", about="Small monsters that grow up, and time to do it",
         core=["Time Wizard", "Thousand Dragon", "Black Dragon's Chick", "Red-Eyes Black Dragon", "Polymerization", "Watapon", "Kuriboh", "Petit Dragon", "Petit Moth", "Cocoon of Evolution", "Great Moth", "Perfectly Ultimate Great Moth", "Troop Dragon", "Masked Dragon", "Armed Dragon LV3", "Armed Dragon LV5", "Armed Dragon LV7", "Silent Swordsman LV3", "Silent Swordsman LV5", "Silent Swordsman LV7", "Mystic Swordsman LV2", "Mystic Swordsman LV4", "Mystic Swordsman LV6", "Level Up!", "Multiply", "Scapegoat", "Creature Swap", "Hane-Hane", "Element Dragon", "Rocket Warrior", "Swordsman of Landstar", "Copycat", "Level Limit - Area B", "Gravity Bind", "The Law of the Normal", "Rush Recklessly", "Marshmallon", "Injection Fairy Lily"], max_level=3, plain=dict(max_level=3), races=["dragon"], words=r"level (1|2|3|4)|baby|small|petit", mix=(42, 11, 7)),
    dict(reach=90, id="dark_magician", name="Dark Magician", about="His apprentices, his spells and his illusions",
         core=["Silent Magician LV4", "Silent Magician LV8", "Level Up!", "Toon World", "Toon Dark Magician", "Dark Magician Girl", "Skilled Dark Magician", "Dark Magician of Chaos", "Magician of Black Chaos", "Black Magic Ritual", "Dark Paladin", "Buster Blader", "Dark Magician Knight", "Sorcerer of Dark Magic", "Dark Flare Knight", "Flame Swordsman", "Knight's Title", "Dark Magic Attack", "Dark Magic Curtain", "Thousand Knives", "Sage's Stone", "Magical Dimension", "Magical Hats", "Mystic Box", "Magic Formula", "Book of Secret Arts", "Dedication through Light and Darkness", "Magic Cylinder", "Magician of Faith", "Apprentice Magician", "Old Vindictive Magician", "Breaker the Magical Warrior", "Royal Magical Library", "Magical Marionette", "Polymerization", "Kuriboh", "Diffusion Wave-Motion", "Yami", "Spell Shield Type-8", "Pitch-Black Power Stone", "Toon Dark Magician Girl"], races=["spellcaster"], words=r"dark magician|spell counter|spellcaster", mix=(35, 17, 8)),
    dict(reach=78, id="blue_eyes_white_dragon", name="Blue-Eyes White Dragon", about="The Legendary Three, and Kaiba's Deck",
         core=["Virus Cannon", "Horus the Black Flame Dragon LV4", "Horus the Black Flame Dragon LV6", "Horus the Black Flame Dragon LV8", "Level Up!", "Toon World", "Blue-Eyes Toon Dragon", "Blue-Eyes Ultimate Dragon", "Blue-Eyes Shining Dragon", "Kaibaman", "Paladin of White Dragon", "White Dragon Ritual", "Burst Stream of Destruction", "Lord of D.", "The Flute of Summoning Dragon", "Dragon Master Knight", "Kaiser Sea Horse", "Polymerization", "Dragon's Rage", "Burst Breath", "Royal Decree", "Vorse Raider", "La Jinn the Mystical Genie of the Lamp", "Crush Card Virus", "Shrink", "Enemy Controller", "Ring of Destruction", "Silent Doom", "Soul Exchange", "Cost Down", "Ancient Lamp", "Battle Ox", "Saggi the Dark Clown", "Ryu-Kishin Powered", "Judge Man", "Swordstalker", "Kaiser Glider", "Spear Dragon", "Luster Dragon", "X-Head Cannon", "Obelisk the Tormentor", "Mountain", "Megamorph", "King Dragun", "Blade Knight", "Different Dimension Dragon", "Dragonic Attack"], races=["dragon"], attrs=["light"], words=r"dragon|blue-eyes|kaiba", mix=(36, 15, 9)),
    dict(reach=90, id="red_eyes_black_dragon", name="Red-Eyes Black Dragon", about="The Red-Eyes family, and Joey's Warriors, luck and nerve",
         core=["Armed Dragon LV3", "Armed Dragon LV5", "Armed Dragon LV7", "Level Up!", "Black Dragon's Chick", "Red-Eyes Black Metal Dragon", "Red-Eyes Darkness Dragon", "Black Skull Dragon", "Meteor Black Dragon", "Summoned Skull", "Meteor Dragon", "Metalmorph", "Inferno Fire Blast", "Polymerization", "Baby Dragon", "Time Wizard", "Thousand Dragon", "Flame Swordsman", "Flame Manipulator", "Masaki the Legendary Swordsman", "Alligator's Sword", "Alligator's Sword Dragon", "Axe Raider", "Gearfried the Iron Knight", "Gearfried the Swordmaster", "Release Restraint", "Rocket Warrior", "Panther Warrior", "Swordsman of Landstar", "Little-Winguard", "Gilford the Lightning", "Salamandra", "Scapegoat", "Graceful Dice", "Skull Dice", "Kunai with Chain", "Roulette Spider", "Magical Arm Shield", "Graverobber", "Lord of D.", "The Flute of Summoning Dragon", "Red-Eyes Wyvern", "Cost Down", "Monster Reborn", "Dragon's Gunfire", "Stamping Destruction", "Call of the Haunted", "Tiger Axe", "Battle Warrior"], plain=dict(races=["dragon", "warrior"]), races=["dragon", "warrior"], attrs=["dark"], words=r"red-eyes|dragon", mix=(37, 14, 9)),
    dict(reach=68, id="gaia_the_dragon_champion", name="Gaia the Dragon Champion", about="Knights and the Dragons they ride",
         core=["Gaia The Fierce Knight", "Curse of Dragon", "Swift Gaia the Fierce Knight", "Polymerization", "Fusion Sage", "De-Fusion", "Spiral Spear Strike", "Black Luster Soldier", "Black Luster Ritual", "Black Luster Soldier - Envoy of the Beginning", "Dragon Master Knight", "Paladin of White Dragon", "Buster Blader", "Chaosrider Gustaph", "Kiryu", "Dark Blade", "Dark Blade the Dragon Knight", "Pitch-Dark Dragon", "Dragon Treasure", "Fairy Meteor Crush", "Big Bang Shot", "Reinforcement of the Army", "Stamping Destruction", "Lord of D.", "The Flute of Summoning Dragon", "Cost Down", "Spear Dragon", "Element Dragon", "King of the Swamp", "Mountain", "Sogen", "Cave Dragon", "The Dragon Dwelling in the Cave", "Luster Dragon", "Union Rider", "Mausoleum of the Emperor"], races=["dragon", "warrior"], words=r"dragon|warrior|piercing|def.{0,30}battle damage", mix=(40, 14, 6)),
    dict(reach=68, id="curse_of_dragon", name="Curse of Dragon", about="Dragons fed on Spell Cards",
         core=["Dragon's Rage", "Burst Breath", "The Dragon's Bead", "Call of the Haunted", "Magic Cylinder", "Dark Magician", "Blue-Eyes White Dragon", "Level Up!", "Gaia The Fierce Knight", "Gaia the Dragon Champion", "Polymerization", "Dragon's Gunfire", "Stamping Destruction", "A Wingbeat of Giant Dragon", "Dragon Treasure", "Dragonic Attack", "Spell Absorption", "Spell Reproduction", "Magical Stone Excavation", "Double Spell", "Inferno Fire Blast", "Burst Stream of Destruction", "Spear Dragon", "Horus the Black Flame Dragon LV4", "Horus the Black Flame Dragon LV6", "Horus the Black Flame Dragon LV8", "Dark Snake Syndrome", "Dragon Zombie", "Cave Dragon", "Tyrant Dragon", "Lord of D.", "The Flute of Summoning Dragon", "Spirit Ryu", "Masked Dragon", "Mirage Dragon", "Thousand Knives", "Raigeki", "Lightning Vortex", "Molten Destruction", "Magician of Faith", "Dark Magician Girl", "Emergency Provisions", "Super Rejuvenation"], races=["dragon"], words=r"dragon|spell card", mix=(34, 20, 6)),
    dict(reach=47, id="skull_servant", name="Skull Servant", about="The whole GY as a second hand",
         core=["Coffin Seller", "Skull Servant", "Book of Life", "Call of the Mummy", "Card of Safe Return", "Pyramid Turtle", "Ryu Kokki", "Spirit Reaper", "Regenerating Mummy", "Despair from the Dark", "Foolish Burial", "Painful Choice", "Graceful Charity", "Card Destruction", "Magical Merchant", "Monster Gate", "Needle Worm", "The 13th Grave", "Clown Zombie", "Dragon Zombie", "Armored Zombie", "Flame Ghost", "Call of the Haunted", "Monster Reborn", "Premature Burial", "The Earl of Demise", "Des Lacooda", "Master Kyonshee", "Poison Mummy", "Night Assailant", "Skull Lair", "Robbin' Zombie", "Soul Absorption", "Multiplication of Ants", "The Law of the Normal", "Backup Soldier", "Dark Factory of Mass Production", "Human-Wave Tactics", "Chaos Necromancer", "Shadow Ghoul", "Tutan Mask", "Dimension Fusion"], races=["zombie"], words=r"zombie|graveyard|\bgy\b", mix=(40, 13, 7)),
    dict(reach=57, id="vampire_lord", name="Vampire Lord", about="Drains the opponent's Deck and LP",
         core=["Vampire Genesis", "Vampire Lady", "Vampire Baby", "Vampiric Orchis", "Dark Dust Spirit", "Pyramid Turtle", "Book of Life", "Call of the Mummy", "Ryu Kokki", "Needle Worm", "Morphing Jar", "Morphing Jar #2", "Cyber Jar", "Gravekeeper's Servant", "Card Destruction", "Don Zaloog", "Dark Scorpion - Cliff the Trap Remover", "Dark Mimic LV1", "Dark Mimic LV3", "Level Up!", "Nightmare's Steelcage", "Robbin' Goblin", "Robbin' Zombie", "Spirit Reaper", "The Bistro Butcher", "Drop Off", "Delinquent Duo", "Draining Shield", "Graverobber", "Graverobber's Retribution", "Creature Swap", "Snatch Steal", "Brain Control", "Fushioh Richie", "Great Dezard", "Double Coston", "Patrician of Darkness", "Skull Knight #2", "Kycoo the Ghost Destroyer", "Bait Doll", "The Paths of Destiny", "Mystic Tomato", "Soul-Absorbing Bone Tower"], plain=dict(races=["zombie"]), races=["zombie", "fiend"], attrs=["dark"], words=r"zombie|vampire|opponent.{0,30}deck|top .{0,20}deck|gain .{0,20}(lp|life points)", mix=(39, 12, 9)),
    dict(reach=52, id="pumpking_the_king_of_ghosts", name="Pumpking the King of Ghosts", about="Plants that fall so Zombies can rise",
         core=["Castle of Dark Illusions", "Dandylion", "Lonefire Blossom", "Fairy King Truesdale", "Gigaplant", "Wall Shadow", "Pyramid Turtle", "Book of Life", "Call of the Mummy", "Ryu Kokki", "Des Dendle", "Vampiric Orchis", "Queen of Autumn Leaves", "Griggle", "Man-Eating Plant", "Bean Soldier", "Botanical Lion", "Gravedigger Ghoul", "Forest", "Vile Germs", "Violet Crystal", "Eradicating Aerosol", "Plant Food Chain", "Blast Held by a Tribute", "Wicked-Breaking Flamberge - Baou", "The World Tree", "Token Thanksgiving", "Mystic Plasma Zone", "Yami", "Mystic Tomato", "Rose Spectre of Dunn", "Fire Sorcerer", "Cure Mermaid", "Snake Fang", "Creature Swap", "Reaper on the Nightmare", "Spirit Reaper", "Ultimate Offering", "Call of the Haunted", "Tribute to the Doomed"], races=["zombie", "plant"], words=r"zombie|plant|tribute|token", mix=(44, 10, 6)),
]
