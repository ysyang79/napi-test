Object.defineProperty(exports, '__esModule', { value: true })
var napi = require('./index')
console.log(napi.plus100(10))

const space = napi.getSpace(9223372036854775807n)
// const space = napi.getSpace(9223372036854775000n)
console.log('space:', space)

console.log(napi.printSpace(space))

const grid = napi.getGrid(9223372036854775807n)
console.log('grid:', grid)

napi.printGrid(grid)
