'use client';

import { BookOpen, Plus, Search, Filter, FolderOpen, FileText, Type } from 'lucide-react';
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

export function Knowledge() {
  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-3xl font-bold tracking-tight flex items-center gap-2">
            <BookOpen className="h-8 w-8" />
            Knowledge
          </h1>
          <p className="text-muted-foreground">Organize your notes, wikis, and documentation</p>
        </div>
        <div className="flex gap-2">
          <Button variant="outline"><Filter className="h-4 w-4 mr-2" /> Filters</Button>
          <Button><Plus className="h-4 w-4 mr-2" /> New Note</Button>
        </div>
      </div>

      <div className="grid gap-6 lg:grid-cols-4">
        {/* Sidebar - Collections */}
        <Card className="lg:col-span-1 h-fit">
          <CardHeader>
            <CardTitle className="flex items-center gap-2">
              <FolderOpen className="h-5 w-5" />
              Collections
            </CardTitle>
          </CardHeader>
          <CardContent className="p-0">
            <nav className="space-y-1 p-2">
              {[
                { name: 'All Notes', count: 156, icon: FileText },
                { name: 'Getting Started', count: 12, icon: BookOpen },
                { name: 'Architecture', count: 34, icon: Type },
                { name: 'API Reference', count: 28, icon: FileText },
                { name: 'Meeting Notes', count: 45, icon: FileText },
                { name: 'Personal', count: 37, icon: FileText },
              ].map((collection, index) => (
                <button
                  key={index}
                  className="w-full flex items-center gap-3 px-3 py-2 rounded-lg text-sm hover:bg-accent transition-colors"
                >
                  <collection.icon className="h-4 w-4 text-muted-foreground" />
                  <span className="flex-1 text-left">{collection.name}</span>
                  <span className="px-2 py-0.5 text-xs rounded-full bg-muted text-muted-foreground">{collection.count}</span>
                </button>
              ))}
              <div className="pt-2 border-t mx-2">
                <Button variant="ghost" size="sm" className="w-full justify-start gap-2">
                  <Plus className="h-4 w-4" />
                  New Collection
                </Button>
              </div>
            </nav>
          </CardContent>
        </Card>

        {/* Main Content - Notes List */}
        <Card className="lg:col-span-3">
          <CardHeader>
            <div className="flex items-center justify-between">
              <CardTitle>Notes</CardTitle>
              <div className="flex items-center gap-2">
                <Input placeholder="Search notes..." className="w-64" />
                <Select>
                  <SelectTrigger className="w-[150px]"><SelectValue placeholder="Sort by" /></SelectTrigger>
                  <SelectContent>
                    <SelectItem value="updated">Recently Updated</SelectItem>
                    <SelectItem value="created">Recently Created</SelectItem>
                    <SelectItem value="title">Title</SelectItem>
                  </SelectContent>
                </Select>
              </div>
            </div>
          </CardHeader>
          <CardContent>
            <div className="space-y-3">
              {[
                { title: 'Getting Started with KoreOS', collection: 'Getting Started', updated: '2 hours ago', tags: ['guide', 'basics'] },
                { title: 'System Architecture Overview', collection: 'Architecture', updated: '1 day ago', tags: ['architecture', 'design'] },
                { title: 'API Authentication Guide', collection: 'API Reference', updated: '3 days ago', tags: ['api', 'auth'] },
                { title: 'Sprint Planning Notes - Jan 15', collection: 'Meeting Notes', updated: '1 week ago', tags: ['meeting', 'planning'] },
                { title: 'Personal Goals 2024', collection: 'Personal', updated: '2 weeks ago', tags: ['goals', 'personal'] },
              ].map((note, index) => (
                <div key={index} className="flex items-center justify-between p-3 rounded-lg border hover:bg-accent/50 transition-colors">
                  <div className="flex items-center gap-4 flex-1 min-w-0">
                    <div className="h-10 w-10 rounded-lg bg-muted flex items-center justify-center flex-shrink-0">
                      <FileText className="h-5 w-5 text-muted-foreground" />
                    </div>
                    <div className="min-w-0">
                      <h4 className="font-medium truncate">{note.title}</h4>
                      <p className="text-sm text-muted-foreground">{note.collection}</p>
                    </div>
                  </div>
                  <div className="flex items-center gap-3">
                    <div className="flex gap-1">
                      {note.tags.map((tag) => (
                        <span key={tag} className="px-2 py-0.5 text-xs rounded bg-muted text-muted-foreground">{tag}</span>
                      ))}
                    </div>
                    <span className="text-xs text-muted-foreground">{note.updated}</span>
                  </div>
                </div>
              ))}
            </div>
          </CardContent>
        </Card>
      </div>
    </div>
  );
}