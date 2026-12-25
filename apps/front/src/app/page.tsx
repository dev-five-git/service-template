import { Box } from '@devup-ui/react'
import type { Metadata } from 'next'

export const metadata: Metadata = {
  title: { absolute: 'Devfive' },
  description: 'Devfive',
}

export default function HomePage() {
  return (
    <Box bg="red" color="white">
      HomePage
    </Box>
  )
}
