// @ts-check

import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { writePreviews } from '../previews/previews.mjs'
import { buildWorld } from './pipeline.mjs'
import { validateDocument } from './validate.mjs'
import { writeWorld } from './writer.mjs'

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..')
const configPath = process.argv[2]

if (!configPath) {
  console.error('usage: node tools/precompute/build.mjs <world config path>')
  process.exit(1)
}

const started = performance.now()
const built = await buildWorld(configPath, ROOT)
const outDir = path.join(ROOT, built.config.output)
const manifest = await writeWorld(outDir, built)
const problems = await validateDocument('manifest', manifest)

if (problems.length > 0) {
  console.error(`manifest is invalid:\n${problems.join('\n')}`)
  process.exit(1)
}

const previewDir = path.join(ROOT, 'build/previews', built.config.game)
const previews = await writePreviews(previewDir, built)
const totalProps = built.propReport.reduce((sum, row) => sum + row.placed, 0)

console.log(`world: ${path.relative(ROOT, outDir)}`)

for (const [name, file] of Object.entries(manifest.files)) {
  console.log(`  ${name.padEnd(10)} ${String(file.bytes).padStart(9)} bytes  ${file.path}`)
}

console.log(`landmarks: ${manifest.landmarks.length}, bridges: ${manifest.bridges.length}`)
console.log(`props: ${totalProps}`)
console.table(built.propReport.map((row) => ({
  terrain: row.terrain,
  kind: row.kind,
  placed: row.placed,
  per100m2: Number(row.per100m2.toFixed(2)),
  target: row.target.join('–'),
})))
console.log(`previews: ${path.relative(ROOT, previewDir)}/{${previews.join(', ')}}`)
console.log(`done in ${((performance.now() - started) / 1000).toFixed(1)} s`)
