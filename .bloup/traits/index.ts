import rsConst from "./rsConst.ts"
import rsDomain from "./rsDomain.ts"
import rsLogic from "./rsLogic.ts"
import rsPort from "./rsPort.ts"
import rsTypes from "./rsTypes.ts"

const traits = [rsDomain, rsLogic, rsTypes, rsPort, rsConst]

export type TraitName = (typeof traits)[number]["name"]

export default traits
