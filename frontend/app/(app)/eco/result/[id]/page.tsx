'use client';
import { EcoResult } from '@/components/views/dean-eco';

export default function Page({ params }: { params: any }) {
  return <EcoResult id={params.id} />;
}
