'use client';
import { ChairFormFillup } from '@/components/views/chair';

export default function Page({ params }: { params: any }) {
  return <ChairFormFillup id={params.id} />;
}
