'use client';
import { TabsheetPage } from '@/components/views/common';

export default function Page({ params }: { params: any }) {
  return <TabsheetPage id={params.id} />;
}
