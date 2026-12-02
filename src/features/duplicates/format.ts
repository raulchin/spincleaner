const numbers = new Intl.NumberFormat('es')

export const bytesLabel = (bytes: string | null | undefined) =>
  bytes == null ? 'No disponible' : `${numbers.format(BigInt(bytes))} bytes`
