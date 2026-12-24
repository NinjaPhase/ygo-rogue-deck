# The planned sigils and groups

Written by `tools/spirit/sigil_tables.py` from the `.json` files here: edit those,
then run it. What they are for, and how the text reads, is in
[COMMON_SIGILS.md](../COMMON_SIGILS.md).

59 sigils in 18 groups: 30 common, 21 rare, 6 super, 2 ultra.

| Group | Built on | Pool | Asks you to | Sigils |
|---|---|---|---|---|
| **Treasury** | Coins and shops | Any Deck | Save or spend | 8 |
| **Old Guard** | Normal Monsters on the field | 45% | Play plain cards | 6 |
| **Storybook** | Normal Monsters in your GY | 45% | Fill the GY with different ones | 6 |
| **Little Army** | Level 3 or lower monsters, many at once | 38% | Fill the field | 7 |
| **Giant Slayers** | Level 3 or lower monsters against big ones | 38% | Attack upwards | 6 |
| **Hornet Nest** | Level 3 or lower monsters that are destroyed | 38% | Let them die | 6 |
| **Beanstalk** | Level 3 or lower monsters that grow, then are Tributed | 38% | Keep them alive | 6 |
| **Jack-in-the-Box** | Face-down monsters. 54 of the 75 FLIP monsters are Level 3 or lower | 6% (FLIP) | Set them, then flip them | 7 |
| **Front Line** | Level 4 monsters side by side | 36% | Keep 2 on the field | 6 |
| **Tag Team** | Level 4 monsters attacking in turn | 36% | Attack in the right order | 6 |
| **Twilight** | LIGHT and DARK monsters together | 42% | Mix the two, and fill the GY | 6 |
| **Daylight** | LIGHT monsters and gaining LP | 13% | Gain LP often | 7 |
| **Nightfall** | DARK monsters and your GY | 29% | Fill the GY with DARK monsters | 6 |
| **Element Wheel** | Attribute weaknesses | Any Deck | Pick your battles | 7 |
| **Brushfire** | FIRE and WIND monsters, and effect damage | 15% | Attack with everything | 6 |
| **Mudslide** | EARTH and WATER monsters, and battle positions | 43% | Hold, and bog your opponent down | 6 |
| **Spectrum** | Many Attributes | Any Deck | Control one of each | 8 |
| **Monochrome** | One Attribute | Any Deck | Control only one | 8 |
| **Ambush** | Trap Cards | Any Deck | Set Trap Cards | 0 |
| **Barrier** | Focus monsters | Any Deck | Protect your focus monsters | 0 |

Pool is the share of the game's scripted Main Deck monsters. A sigil is in the file
of its first group.

## Coins and shops

Coins that also count in Duels, so a shop sigil earns its slot. [`00_coins_and_shops.json`](00_coins_and_shops.json)

### Treasury

| Rank | Effect |
|---|---|
| **Rank I** | Each time you win a Duel, earn 15 additional coins. |
| **Rank II** | Monsters you control gain 100 ATK for each 100 coins you have (max. 300). |
| **Rank III** | Once per Duel, you can pay 50 coins; draw 2 cards. |

### Sigils

| Sigil | Effect | Groups | Rarity |
|---|---|---|---|
| **Piggy Bank** | Each time you win a Duel, earn 20 additional coins. | Treasury, Old Guard | Common |
| **Hand-Me-Downs** | Each time you win a Duel, add 1 random Normal Monster from your opponent's Deck to your Trunk. | Treasury, Storybook | Common |
| **Loyalty Card** | Cards, packs, and sigils in shops cost 20% less. | Treasury, Front Line | Rare |
| **Prize Belt** | Each time a Level 4 monster you control destroys a monster by battle, earn 5 additional coins if you win the Duel (max. 25). | Treasury, Tag Team | Common |
| **Pocket Money** | Each time you win a Duel, earn 3 additional coins for each Level 3 or lower monster in your Deck. | Treasury, Little Army | Common |
| **Shop Sign** | Shops sell 1 additional sigil. | Treasury, Jack-in-the-Box | Rare |
| **Pawn Ticket** | Each time you banish a card from your GY, earn 5 additional coins if you win the Duel (max. 25). | Treasury, Twilight | Common |
| **Wanted Poster** | Each time a monster you control destroys a monster weak to its Attribute by battle, earn 5 additional coins if you win the Duel (max. 25). | Treasury, Element Wheel | Common |

## Normal Monsters

Plain cards made strong: on the field, or from the GY. [`01_normal_monsters.json`](01_normal_monsters.json)

### Old Guard

| Rank | Effect |
|---|---|
| **Rank I** | Normal Monsters you control gain 200 ATK/DEF. |
| **Rank II** | Once per turn, during your Standby Phase, you can add 1 Normal Monster from your GY to your hand. |
| **Rank III** | Normal Monsters you control cannot be destroyed by card effects. |

### Storybook

| Rank | Effect |
|---|---|
| **Rank I** | Monsters you control gain 100 ATK for each Normal Monster with a different name in your GY (max. 500). |
| **Rank II** | Once per turn, you can shuffle 3 Normal Monsters from your GY into your Deck; draw 1 card. |
| **Rank III** | Once per Duel, you can Special Summon 1 Normal Monster from your GY. |

### Sigils

| Sigil | Effect | Groups | Rarity |
|---|---|---|---|
| **Plain Steel** | Normal Monsters you control gain 300 ATK. | Old Guard, Front Line | Common |
| **Drill Manual** | At the start of the Duel: Add 1 random Level 4 Normal Monster from your Deck to your hand. | Old Guard, Tag Team | Rare |
| **Lunch Box** | Each time you Normal Summon a Normal Monster, gain 300 LP. | Old Guard, Daylight | Common |
| **Tin Soldier** | Once per turn, if a Level 3 or lower monster you control is destroyed by battle: You can add 1 Level 3 or lower Normal Monster from your Deck to your hand. | Old Guard, Hornet Nest | Rare |
| **Matching Scarves** | Each Normal Monster you control gains 200 ATK for each other monster you control with the same Attribute. | Old Guard, Monochrome | Rare |
| **Old Photograph** | LIGHT Normal Monsters and DARK Normal Monsters you control gain 400 ATK. | Storybook, Twilight | Common |
| **Bookmark** | Once per turn, you can send 1 Normal Monster from your Deck to the GY. | Storybook, Nightfall | Super |
| **Bedtime Story** | Each time a Normal Monster is sent to your GY, gain 300 LP. | Storybook, Daylight | Common |
| **Pressed Flower** | Once per turn, during your End Phase, you can add 1 Level 3 or lower Normal Monster from your GY to your hand. | Storybook, Beanstalk | Rare |
| **Stamp Book** | While there are Normal Monsters with 3 or more different Attributes in your GY, monsters you control gain 400 ATK. | Storybook, Spectrum | Rare |

## Level 3 or lower monsters

Five ways to win with small monsters: many, brave, spiteful, growing or hidden. [`02_level_3_or_lower.json`](02_level_3_or_lower.json)

### Little Army

| Rank | Effect |
|---|---|
| **Rank I** | Level 3 or lower monsters you control gain 100 ATK for each Level 3 or lower monster you control. |
| **Rank II** | Once per turn, if you Normal Summon a monster: You can Special Summon 1 Level 3 or lower monster from your hand. |
| **Rank III** | The Rank II effect can Special Summon from your hand or GY instead of only your hand. |

### Giant Slayers

| Rank | Effect |
|---|---|
| **Rank I** | Each Level 3 or lower monster you control gains 500 ATK while battling a Level 5 or higher monster. |
| **Rank II** | Each time a Level 3 or lower monster you control destroys a Level 5 or higher monster by battle, inflict 1000 damage to your opponent. |
| **Rank III** | Once per turn, you can target 1 Level 5 or higher monster your opponent controls; halve that monster's ATK until the end of this turn. |

### Hornet Nest

| Rank | Effect |
|---|---|
| **Rank I** | Each time a Level 3 or lower monster you control is destroyed, inflict 300 damage to your opponent. |
| **Rank II** | Once per turn, if a Level 3 or lower monster you control is destroyed by battle: You can destroy the monster that destroyed that monster. |
| **Rank III** | Once per turn, if a Level 3 or lower monster you control is destroyed: You can Special Summon 1 Level 3 or lower monster with a different name from your GY. |

### Beanstalk

| Rank | Effect |
|---|---|
| **Rank I** | Each time your Standby Phase begins, Level 3 or lower monsters you control gain 200 ATK. |
| **Rank II** | You can treat 1 Level 3 or lower monster you control as 2 Tributes for the Tribute Summon of a monster. |
| **Rank III** | Once per turn, if you Tribute Summon a monster: You can Special Summon 1 Level 3 or lower monster from your GY. |

### Jack-in-the-Box

| Rank | Effect |
|---|---|
| **Rank I** | Each time a monster you control is flipped face-up, inflict 300 damage to your opponent. |
| **Rank II** | Once per turn, you can target 1 Level 3 or lower monster you control; change that monster to face-down Defense Position. |
| **Rank III** | Once per turn, if a monster you control is flipped face-up: Draw 1 card. |

### Sigils

| Sigil | Effect | Groups | Rarity |
|---|---|---|---|
| **Marching Boots** | While you control 2 or more monsters, monsters you control gain 200 ATK/DEF. | Little Army, Front Line | Common |
| **Toy Drum** | While you control 3 or more Level 3 or lower monsters, Level 3 or lower monsters you control gain 400 ATK. | Little Army, Giant Slayers | Rare |
| **Watering Can** | Once per turn, you can target 1 Level 3 or lower monster you control; that monster gains 300 ATK/DEF. | Little Army, Beanstalk | Rare |
| **Popcorn Box** | Once per turn, if a monster you control is flipped face-up: You can Special Summon 1 Level 3 or lower monster from your hand. | Little Army, Jack-in-the-Box | Super |
| **Short Sword** | Level 4 or lower monsters you control gain 200 ATK. | Giant Slayers, Front Line | Common |
| **Slingshot** | Each time a Level 3 or lower monster you control attacks, inflict 200 damage to your opponent. | Giant Slayers, Brushfire | Common |
| **Tape Measure** | While a Level 3 or lower monster you control battles, that monster gains ATK equal to the Level of your opponent's battling monster x 100. | Giant Slayers, Element Wheel | Super |
| **Banana Peel** | Once per turn, if your opponent Summons a Level 5 or higher monster: You can change that monster to Defense Position. | Giant Slayers, Mudslide | Rare |
| **Trophy Tooth** | Once per turn, if a monster you control destroys a monster with a higher Level by battle: Draw 1 card. | Giant Slayers, Tag Team | Rare |
| **Firecracker** | Once per turn, if your opponent takes effect damage: Inflict 300 damage to your opponent. | Hornet Nest, Brushfire | Rare |
| **Honey Jar** | Each time a monster you control is destroyed, gain 300 LP. | Hornet Nest, Daylight | Common |
| **Burr** | Each time a monster you control is destroyed by battle, the monster that destroyed that monster loses 500 ATK. | Hornet Nest, Mudslide | Common |
| **Black Ribbon** | While there are 5 or more monsters in your GY, monsters you control gain 300 ATK. | Hornet Nest, Nightfall | Common |
| **Dominoes** | Once per turn, if a monster you control is destroyed by battle: Monsters you control gain 400 ATK until the end of your next turn. | Hornet Nest, Tag Team | Rare |
| **Stepladder** | Once per turn, you can target 1 Level 3 or lower monster you control; that monster's Level becomes 4 until the end of this turn. | Beanstalk, Front Line | Common |
| **Growth Chart** | Once per turn, if you Tribute Summon a monster: Draw 1 card. | Beanstalk, Nightfall | Super |
| **Seed Packet** | At the start of the Duel: Add 1 random Level 2 or lower monster from your Deck to your hand. | Beanstalk, Jack-in-the-Box | Rare |
| **Sunflower** | Once per turn, during your Standby Phase: Gain 200 LP for each monster you control. | Beanstalk, Daylight | Common |
| **Pillow Fort** | Defense Position monsters you control gain 500 DEF. | Jack-in-the-Box, Mudslide | Common |
| **Sleepover Tent** | Each time you Set a monster, gain 300 LP. | Jack-in-the-Box, Daylight | Common |
| **Paper Mask** | Face-down monsters you control cannot be destroyed by card effects. | Jack-in-the-Box, Nightfall | Rare |
| **Spring Coil** | Each time a monster you control is flipped face-up, that monster gains 500 ATK. | Jack-in-the-Box, Tag Team | Common |

## Level 4 monsters

No Tributes needed: strong at once, stronger in pairs. [`03_level_4.json`](03_level_4.json)

### Front Line

| Rank | Effect |
|---|---|
| **Rank I** | While you control 2 or more Level 4 monsters, Level 4 monsters you control gain 300 ATK. |
| **Rank II** | Once per turn, if a Level 4 monster you control is destroyed by battle: You can add 1 Level 4 monster with 1500 or less ATK from your Deck to your hand. |
| **Rank III** | You can Normal Summon 1 Level 4 monster per turn in addition to your Normal Summon/Set. |

### Tag Team

| Rank | Effect |
|---|---|
| **Rank I** | Each time a Level 4 monster you control destroys a monster by battle, other Level 4 monsters you control gain 300 ATK until the end of this turn. |
| **Rank II** | The first Level 4 monster you control that destroys a monster by battle per turn can make a second attack. |
| **Rank III** | Once per turn, during your End Phase, if 2 or more monsters your opponent controlled were destroyed by battle this turn: Draw 1 card. |

### Sigils

| Sigil | Effect | Groups | Rarity |
|---|---|---|---|
| **Relay Baton** | Each time you Normal Summon a Level 4 monster, monsters you control with a different Attribute gain 300 ATK until the end of this turn. | Front Line, Spectrum | Rare |
| **Friendship Bracelet** | While you control exactly 2 monsters, both with the same Attribute, monsters you control gain 400 ATK. | Tag Team, Monochrome | Common |

## LIGHT and DARK monsters

One, the other, or both. [`04_light_and_dark.json`](04_light_and_dark.json)

### Twilight

| Rank | Effect |
|---|---|
| **Rank I** | While you control a LIGHT monster and a DARK monster, LIGHT monsters and DARK monsters you control gain 300 ATK/DEF. |
| **Rank II** | Once per turn, you can banish 1 LIGHT monster and 1 DARK monster from your GY; draw 1 card. |
| **Rank III** | The Rank II effect can destroy 1 card on the field instead of drawing 1 card. |

### Daylight

| Rank | Effect |
|---|---|
| **Rank I** | Each time you gain LP, LIGHT monsters you control gain 200 ATK until the end of this turn. |
| **Rank II** | Each time a LIGHT monster you control destroys a monster by battle, gain 500 LP. |
| **Rank III** | While your LP are higher than your opponent's, LIGHT monsters you control cannot be destroyed by card effects. |

### Nightfall

| Rank | Effect |
|---|---|
| **Rank I** | DARK monsters you control gain 100 ATK for each DARK monster in your GY (max. 500). |
| **Rank II** | Once per turn, if a DARK monster you control is destroyed by battle: Your opponent discards 1 random card. |
| **Rank III** | Once per Duel, you can Special Summon 1 DARK monster with 2000 or less ATK from your GY. |

### Sigils

| Sigil | Effect | Groups | Rarity |
|---|---|---|---|
| **Sundial** | During your turn, LIGHT monsters you control gain 400 ATK. During your opponent's turn, DARK monsters you control gain 400 ATK. | Twilight, Spectrum | Rare |
| **Half Mask** | LIGHT monsters and DARK monsters you control are treated as both LIGHT and DARK. | Twilight, Nightfall | Ultra |
| **Eclipse Lens** | LIGHT monsters you control gain 500 ATK while battling a DARK monster. DARK monsters you control gain 500 ATK while battling a LIGHT monster. | Twilight, Element Wheel | Common |
| **Moth Lantern** | Each time a LIGHT or DARK monster you control destroys a monster by battle, gain 500 LP. | Twilight, Daylight | Common |
| **Silver Bell** | LIGHT monsters you control gain 200 ATK/DEF. | Daylight, Monochrome | Common |
| **Raven Feather** | DARK monsters you control gain 200 ATK/DEF. | Nightfall, Monochrome | Common |

## EARTH, WATER, FIRE and WIND monsters

Attribute weaknesses, and two pairs of elements that work together. The wheel is in COMMON_SIGILS.md. [`05_elements.json`](05_elements.json)

### Element Wheel

| Rank | Effect |
|---|---|
| **Rank I** | Each monster you control gains 300 ATK while battling a monster weak to its Attribute. |
| **Rank II** | The Rank I effect gives 600 ATK instead of 300. |
| **Rank III** | Once per turn, if a monster you control destroys a monster weak to its Attribute by battle: Draw 1 card. |

### Brushfire

| Rank | Effect |
|---|---|
| **Rank I** | Each time a FIRE or WIND monster you control attacks, inflict 200 damage to your opponent. |
| **Rank II** | Each time your opponent takes effect damage, FIRE monsters and WIND monsters you control gain 100 ATK until the end of this turn. |
| **Rank III** | Once per turn, if your opponent takes effect damage: You can return 1 Spell/Trap Card your opponent controls to the hand. |

### Mudslide

| Rank | Effect |
|---|---|
| **Rank I** | Monsters your opponent controls lose 100 ATK for each EARTH or WATER monster you control. |
| **Rank II** | Once per turn, if a monster your opponent controls attacks an EARTH or WATER monster you control: Change that attacking monster to Defense Position after damage calculation. |
| **Rank III** | The battle positions of Defense Position monsters your opponent controls cannot be changed. |

### Sigils

| Sigil | Effect | Groups | Rarity |
|---|---|---|---|
| **Weather Vane** | Once per turn, you can change the Attribute of all monsters your opponent controls to 1 Attribute of your choice until the end of this turn. | Element Wheel, Spectrum | Ultra |
| **Kindling** | Each time a FIRE monster you control destroys a monster by battle, inflict 300 damage to your opponent. | Brushfire, Element Wheel | Common |
| **Bellows** | FIRE monsters and WIND monsters you control gain 200 ATK/DEF. | Brushfire, Element Wheel | Common |
| **Paper Kite** | Once per turn, if you Normal Summon a WIND monster: You can return 1 Spell/Trap Card your opponent controls to the hand. | Brushfire, Little Army | Super |
| **Matchbox** | Once per turn, you can discard 1 FIRE or WIND monster; inflict 500 damage to your opponent. | Brushfire, Monochrome | Rare |
| **Rain Barrel** | Each time a WATER monster you control is sent to the GY, gain 300 LP. | Mudslide, Element Wheel | Common |
| **Paving Stone** | The first time per turn an EARTH monster you control would be destroyed by battle, that monster is not destroyed. | Mudslide, Monochrome | Rare |
| **Clay Pot** | EARTH monsters and WATER monsters you control gain 200 ATK/DEF. | Mudslide, Spectrum | Common |

## Any Attribute

As many Attributes as you can, or only one. [`06_any_attribute.json`](06_any_attribute.json)

### Spectrum

| Rank | Effect |
|---|---|
| **Rank I** | Monsters you control gain 100 ATK for each different Attribute among monsters you control. |
| **Rank II** | While you control monsters with 3 or more different Attributes, monsters your opponent controls lose 300 ATK. |
| **Rank III** | Once per turn, during your End Phase, if you control monsters with 3 or more different Attributes: Draw 1 card. |

### Monochrome

| Rank | Effect |
|---|---|
| **Rank I** | While you control 2 or more monsters, all with the same Attribute, monsters you control gain 300 ATK. |
| **Rank II** | Each time you Normal Summon a monster with the same Attribute as another monster you control, inflict 300 damage to your opponent. |
| **Rank III** | Once per turn, if a monster you control is destroyed by battle: You can Special Summon 1 monster with the same Attribute and 1500 or less ATK from your Deck. |

### Sigils

| Sigil | Effect | Groups | Rarity |
|---|---|---|---|
| **Box of Crayons** | While you control monsters with 2 or more different Attributes, Level 3 or lower monsters you control gain 400 ATK. | Spectrum, Little Army | Rare |
| **Paint Set** | Once per turn, you can target 1 monster you control; change that monster's Attribute to 1 Attribute of your choice until the end of this turn. | Spectrum, Monochrome | Rare |
| **Mood Ring** | At the start of the Duel: Declare 1 Attribute. Monsters you control with the declared Attribute gain 300 ATK. | Spectrum, Monochrome | Super |

## Trap Cards and protection

Groups for later: no sigils designed yet. [`07_traps_and_protection.json`](07_traps_and_protection.json)

### Ambush

| Rank | Effect |
|---|---|
| **Rank I** | Your first Trap Card activated per turn inflicts 300 damage to your opponent. |
| **Rank II** | After your first Trap Card activated per turn resolves, draw 1 card. |
| **Rank III** | You can activate 1 Trap Card per turn during the turn it was Set. |

### Barrier

| Rank | Effect |
|---|---|
| **Rank I** | The first time per turn a focus monster you control would be destroyed by battle, that monster is not destroyed. |
| **Rank II** | The Rank I effect also applies to destruction by card effects. |
| **Rank III** | After the Rank I effect applies, destroy the monster that battled your monster, or the card whose effect would have destroyed your monster. |
