/proc/istype(Val, Type)
	set __demir_intrin = "Istype"

/datum/controller/brood

/atom/var/datum/controller/controller
/atom/var/tmp/scratch
/atom/movable

/mob
	parent_type = /atom/movable

/mob/living/brood
	controller = /datum/controller/brood
	scratch = 1

/proc/test()
	var/mob/living/brood/brood = new
	return istype(brood.controller)
