'use client';
import { ChairExaminers } from '@/components/views/chair';

export default function Page({ params }: { params: any }) {
  return <ChairExaminers id={params.id} />;
}
