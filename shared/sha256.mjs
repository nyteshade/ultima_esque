// @ts-check

/**
 * Hashes bytes with SHA-256, in Node and in the browser alike, through the Web Crypto
 * interface both have.
 *
 * A browser offers that interface only to a page served from this machine
 * (`http://127.0.0.1`, as `npm run serve` does) or over HTTPS. Without it a world file
 * cannot be checked, and this says so instead of letting the file through unchecked.
 *
 * @param {ArrayBuffer} bytes - The data to hash.
 * @returns {Promise<string>} Lowercase hex SHA-256: 64 characters, as the world manifest
 *   carries it.
 */
export async function sha256Hex(bytes) {
  const subtle = globalThis.crypto?.subtle

  if (!subtle) {
    throw new Error(
      'Cannot check the world file: this page has no crypto.subtle. '
      + 'Open it from http://127.0.0.1 ("npm run serve") or over HTTPS.',
    )
  }

  const digest = new Uint8Array(await subtle.digest('SHA-256', bytes))

  return Array.from(digest, (byte) => byte.toString(16).padStart(2, '0')).join('')
}
