"""Our duelists against ygo-rogue-duelist's character roster.

Upstream keys every duelist's data (data/character-drafts.json,
loadout-names.json, character-signatures.json, character-progression.json,
loadout-relics.json) by the duelist's index in content.py's CHARACTERS.
Their 25-27 are retired Tournament Pack slots; Dueling Engine (38) isn't
built here. Used by import_loadouts.py and import_weights.py.
"""

# Our character id -> upstream CHARACTERS index.
UPSTREAM = {
    "yami_yugi": 0,
    "seto_kaiba": 1,
    "joey_wheeler": 2,
    "mai_valentine": 3,
    "bandit_keith": 4,
    "lumis_and_umbra": 5,
    "yami_bakura": 6,
    "maximillion_pegasus": 7,
    "rex_raptor": 8,
    "bonz": 9,
    "weevil_underwood": 10,
    "yami_marik": 11,
    "tristan_taylor": 12,
    "yugi_muto": 13,
    "ishizu_ishtar": 14,
    "odion": 15,
    "espa_roba": 16,
    "arkana": 17,
    "mako_tsunami": 18,
    "duke_devlin": 19,
    "noah_kaiba": 20,
    "paradox_brothers": 21,
    "tea_gardner": 22,
    "solomon_muto": 23,
    "mokuba_kaiba": 24,
    "rebecca_hawkins": 28,
    "serenity_wheeler": 29,
    "marik_ishtar": 30,
    "anubis": 31,
    "shadi": 32,
    "panik": 33,
    "dartz": 34,
    "rafael": 35,
    "ryou_bakura": 36,
    "copycat": 37,
    "dueling_engine": 38,
}

# Upstream pack ids whose code here isn't the part after "EN-".
PACKS = {
    # Yami Yugi's loadout has always opened Duelist Legacy Volume.2 for it.
    "WC4-16": "DL2",
}


def pack_code(theirs: str) -> str:
    """Our set code for an upstream pack id: DRAFT-X -> X, EN-MRD -> MRD,
    JP-308 -> 308 (the OCG packs in assets/data/cards/packs/30N.json),
    CUSTOM-STORM-TIDE -> STORM-TIDE (their themed packs)."""
    if theirs in PACKS:
        return PACKS[theirs]
    for prefix in ("DRAFT-", "EN-", "JP-", "CUSTOM-"):
        if theirs.startswith(prefix):
            return theirs[len(prefix):]
    return theirs
