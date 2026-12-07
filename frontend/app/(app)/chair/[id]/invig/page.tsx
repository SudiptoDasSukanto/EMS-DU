'use client';
import { ChairInvigilators } from '@/components/views/chair';

export default function Page({ params }: { params: any }) {
  return <ChairInvigilators id={params.id} />;
}
