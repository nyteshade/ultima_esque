// @ts-check

import { NUMBER_ENCODING, TEXT_ENCODING } from './encode.mjs'

/**
 * Lays a fixture out as JSON text with one case per line, so a changed answer shows up
 * as one changed line in a diff.
 *
 * @param {string} name - The fixture's name, from its case file's name.
 * @param {string} generator - The case file, relative to the root.
 * @param {import('./fixture-source.mjs').FixtureSource} source - The case file's export.
 * @param {import('./fixture-source.mjs').FixtureBody} body - What its `build` returned.
 * @returns {string} The file's text, ending in a newline.
 */
export function renderFixture(name, generator, source, body) {
  const { groups = {}, ...extras } = body
  const header = {
    fixture: name,
    module: source.module,
    generator,
    numbers: NUMBER_ENCODING,
    text: TEXT_ENCODING,
  }
  const lines = Object.entries({ ...header, ...extras })
    .map(([key, value]) => `  ${JSON.stringify(key)}: ${JSON.stringify(value)}`)
  const groupText = Object.entries(groups).map(([group, cases]) => {
    const caseText = cases.map((entry) => `      ${JSON.stringify(entry)}`).join(',\n')

    return `    ${JSON.stringify(group)}: [\n${caseText}\n    ]`
  })

  lines.push(`  "groups": {\n${groupText.join(',\n')}\n  }`)

  return `{\n${lines.join(',\n')}\n}\n`
}
