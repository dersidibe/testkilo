'use client';

import { FileText, Plus, Search, Filter, Grid, List, Download, Edit, MoreHorizontal } from 'lucide-react';
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@/components/ui/select';
import {
  DropdownMenu,
  DropdownMenuTrigger,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuSeparator,
} from '@/components/ui/dropdown-menu';

export function Documents() {
  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-3xl font-bold tracking-tight flex items-center gap-2">
            <FileText className="h-8 w-8" />
            Documents
          </h1>
          <p className="text-muted-foreground">Create and manage your documents</p>
        </div>
        <div className="flex gap-2">
          <Button variant="outline"><Filter className="h-4 w-4 mr-2" /> Filters</Button>
          <Button><Plus className="h-4 w-4 mr-2" /> New Document</Button>
        </div>
      </div>

      <Card>
        <CardHeader>
          <div className="flex flex-wrap items-center justify-between gap-4">
            <CardTitle>All Documents</CardTitle>
            <div className="flex items-center gap-2">
              <Input placeholder="Search documents..." className="w-64" />
              <Select>
                <SelectTrigger className="w-[150px]"><SelectValue placeholder="All types" /></SelectTrigger>
                <SelectContent>
                  <SelectItem value="all">All Types</SelectItem>
                  <SelectItem value="markdown">Markdown</SelectItem>
                  <SelectItem value="specification">Specification</SelectItem>
                  <SelectItem value="meeting_notes">Meeting Notes</SelectItem>
                </SelectContent>
              </Select>
              <Button variant="outline" size="icon"><Grid className="h-4 w-4" /></Button>
              <Button variant="outline" size="icon"><List className="h-4 w-4" /></Button>
            </div>
          </div>
        </CardHeader>
        <CardContent>
          <div className="space-y-3">
            {[
              { title: 'Product Requirements Doc', type: 'specification', status: 'published', updated: '2 hours ago', size: '24 KB' },
              { title: 'API Design Specification', type: 'specification', status: 'draft', updated: '1 day ago', size: '18 KB' },
              { title: 'Sprint 15 Meeting Notes', type: 'meeting_notes', status: 'published', updated: '3 days ago', size: '8 KB' },
              { title: 'Architecture Decision Log', type: 'markdown', status: 'published', updated: '1 week ago', size: '12 KB' },
              { title: 'User Research Findings', type: 'markdown', status: 'draft', updated: '2 weeks ago', size: '35 KB' },
            ].map((doc, index) => (
              <div key={index} className="flex items-center justify-between p-3 rounded-lg border hover:bg-accent/50 transition-colors">
                <div className="flex items-center gap-4 flex-1 min-w-0">
                  <div className="h-10 w-10 rounded-lg bg-muted flex items-center justify-center flex-shrink-0">
                    <FileText className="h-5 w-5 text-muted-foreground" />
                  </div>
                  <div className="min-w-0">
                    <h4 className="font-medium truncate">{doc.title}</h4>
                    <p className="text-sm text-muted-foreground">{doc.type} • {doc.size} • {doc.updated}</p>
                  </div>
                </div>
                <div className="flex items-center gap-3">
                  <span className={cn(
                    'px-2 py-1 text-xs rounded-full',
                    doc.status === 'published' && 'bg-green-100 text-green-700',
                    doc.status === 'draft' && 'bg-yellow-100 text-yellow-700',
                  )}>
                    {doc.status}
                  </span>
                  <DropdownMenu>
                    <DropdownMenuTrigger asChild>
                      <Button variant="ghost" size="icon" className="h-6 w-6 p-0">
                        <MoreHorizontal className="h-4 w-4" />
                      </Button>
                    </DropdownMenuTrigger>
                    <DropdownMenuContent align="end">
                      <DropdownMenuItem>Open</DropdownMenuItem>
                      <DropdownMenuItem>Edit</DropdownMenuItem>
                      <DropdownMenuItem>Duplicate</DropdownMenuItem>
                      <DropdownMenuSeparator />
                      <DropdownMenuItem>Export</DropdownMenuItem>
                      <DropdownMenuItem className="text-destructive">Delete</DropdownMenuItem>
                    </DropdownMenuContent>
                  </DropdownMenu>
                </div>
              </div>
            ))}
          </div>
        </CardContent>
      </Card>
    </div>
  );
}

import { cn } from '@/utils/cn';