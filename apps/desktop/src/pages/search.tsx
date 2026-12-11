'use client';

import { Search as SearchIcon, X, Filter, FileText, FolderKanban, ListTodo, BookOpen, Bot, GitBranch, Clock, User } from 'lucide-react';
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { useState, useEffect } from 'react';
import { cn } from '@/utils/cn';

const mockResults = {
  tasks: [
    { id: 1, title: 'Design new dashboard UI', project: 'Website Redesign', assignee: 'John', status: 'in_progress' },
    { id: 2, title: 'Implement authentication API', project: 'API Migration', assignee: 'Sarah', status: 'completed' },
  ],
  projects: [
    { id: 1, title: 'Website Redesign', status: 'active', tasks: 24 },
    { id: 2, title: 'Mobile App v2', status: 'planning', tasks: 12 },
  ],
  documents: [
    { id: 1, title: 'Product Requirements Doc', type: 'specification', status: 'published' },
    { id: 2, title: 'API Design Specification', type: 'specification', status: 'draft' },
  ],
  knowledge: [
    { id: 1, title: 'Getting Started with KoreOS', collection: 'Getting Started' },
    { id: 2, title: 'System Architecture Overview', collection: 'Architecture' },
  ],
  agents: [
    { id: 1, name: 'Code Reviewer', role: 'Reviewer', status: 'enabled' },
    { id: 2, name: 'Research Assistant', role: 'Researcher', status: 'enabled' },
  ],
};

export function Search() {
  const [query, setQuery] = useState('');
  const [results, setResults] = useState<typeof mockResults | null>(null);
  const [isSearching, setIsSearching] = useState(false);
  type TabId = 'all' | 'tasks' | 'projects' | 'documents' | 'knowledge' | 'agents';
  const [activeTab, setActiveTab] = useState<TabId>('all');

  const tabs: { id: TabId; label: string; icon: React.ComponentType<{ className?: string }> }[] = [
    { id: 'all', label: 'All', icon: SearchIcon },
    { id: 'tasks', label: 'Tasks', icon: ListTodo },
    { id: 'projects', label: 'Projects', icon: FolderKanban },
    { id: 'documents', label: 'Documents', icon: FileText },
    { id: 'knowledge', label: 'Knowledge', icon: BookOpen },
    { id: 'agents', label: 'Agents', icon: Bot },
  ];

  useEffect(() => {
    if (query.trim()) {
      setIsSearching(true);
      const timer = setTimeout(() => {
        setResults(mockResults);
        setIsSearching(false);
      }, 300);
      return () => clearTimeout(timer);
    } else {
      setResults(null);
    }
  }, [query]);

  const totalResults = results
    ? Object.values(results).reduce((acc, arr) => acc + arr.length, 0)
    : 0;

  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-3xl font-bold tracking-tight flex items-center gap-2">
            <SearchIcon className="h-8 w-8" />
            Search
          </h1>
          <p className="text-muted-foreground">Find tasks, projects, documents, and more</p>
        </div>
        <Button variant="outline" onClick={() => setQuery('')}>
          <X className="h-4 w-4 mr-2" />
          Clear
        </Button>
      </div>

      <Card>
        <CardContent className="p-6">
          <div className="relative max-w-3xl mx-auto">
            <SearchIcon className="absolute left-4 top-1/2 -translate-y-1/2 h-5 w-5 text-muted-foreground" />
            <Input
              value={query}
              onChange={(e) => setQuery(e.target.value)}
              placeholder="Search across all workspaces... (⌘K)"
              className="pl-12 pr-12 h-14 text-lg"
              autoFocus
            />
            {query && (
              <Button
                variant="ghost"
                size="icon"
                className="absolute right-3 top-1/2 -translate-y-1/2"
                onClick={() => setQuery('')}
              >
                <X className="h-5 w-5" />
              </Button>
            )}
          </div>

          {query && (
            <div className="mt-4 flex items-center justify-between">
              <div className="flex items-center gap-2">
                <Filter className="h-4 w-4 text-muted-foreground" />
                <span className="text-sm text-muted-foreground">
                  {totalResults} result{totalResults !== 1 ? 's' : ''} found
                </span>
                {isSearching && <span className="text-sm text-muted-foreground">Searching...</span>}
              </div>
              <div className="flex gap-1" role="tablist">
                {tabs.map((tab) => (
                  <button
                    key={tab.id}
                    role="tab"
                    aria-selected={activeTab === tab.id}
                    onClick={() => setActiveTab(tab.id)}
                    className={cn(
                      'px-3 py-1.5 text-sm rounded-md transition-colors',
                      activeTab === tab.id
                        ? 'bg-primary text-primary-foreground'
                        : 'text-muted-foreground hover:bg-accent hover:text-accent-foreground'
                    )}
                  >
                    <tab.icon className="h-4 w-4 mr-1.5" />
                    {tab.label}
                  </button>
                ))}
              </div>
            </div>
          )}

          {results && (
            <div className="mt-6 space-y-6">
              {activeTab === 'all' || activeTab === 'tasks' ? (
                <section>
                  <h3 className="text-lg font-semibold flex items-center gap-2">
                    <ListTodo className="h-5 w-5" />
                    Tasks ({results.tasks.length})
                  </h3>
                  <div className="mt-3 space-y-2">
                    {results.tasks.map((task) => (
                      <div key={task.id} className="flex items-center justify-between p-3 rounded-lg border hover:bg-accent/50">
                        <div className="flex items-center gap-3">
                          <span className={cn(
                            'px-2 py-0.5 text-xs rounded-full',
                            task.status === 'completed' && 'bg-green-100 text-green-700',
                            task.status === 'in_progress' && 'bg-blue-100 text-blue-700',
                            task.status === 'inbox' && 'bg-gray-100 text-gray-700',
                          )}>
                            {task.status}
                          </span>
                          <div>
                            <p className="font-medium">{task.title}</p>
                            <p className="text-sm text-muted-foreground">{task.project} • {task.assignee}</p>
                          </div>
                        </div>
                        <Button variant="ghost" size="icon">Open</Button>
                      </div>
                    ))}
                  </div>
                </section>
              ) : null}

              {activeTab === 'all' || activeTab === 'projects' ? (
                <section>
                  <h3 className="text-lg font-semibold flex items-center gap-2">
                    <FolderKanban className="h-5 w-5" />
                    Projects ({results.projects.length})
                  </h3>
                  <div className="mt-3 space-y-2">
                    {results.projects.map((project) => (
                      <div key={project.id} className="flex items-center justify-between p-3 rounded-lg border hover:bg-accent/50">
                        <div>
                          <p className="font-medium">{project.title}</p>
                          <p className="text-sm text-muted-foreground">{project.tasks} tasks</p>
                        </div>
                        <span className={cn(
                          'px-2 py-0.5 text-xs rounded-full',
                          project.status === 'active' && 'bg-green-100 text-green-700',
                          project.status === 'planning' && 'bg-blue-100 text-blue-700',
                        )}>
                          {project.status}
                        </span>
                      </div>
                    ))}
                  </div>
                </section>
              ) : null}

              {activeTab === 'all' || activeTab === 'documents' ? (
                <section>
                  <h3 className="text-lg font-semibold flex items-center gap-2">
                    <FileText className="h-5 w-5" />
                    Documents ({results.documents.length})
                  </h3>
                  <div className="mt-3 space-y-2">
                    {results.documents.map((doc) => (
                      <div key={doc.id} className="flex items-center justify-between p-3 rounded-lg border hover:bg-accent/50">
                        <div>
                          <p className="font-medium">{doc.title}</p>
                          <p className="text-sm text-muted-foreground">{doc.type} • {doc.status}</p>
                        </div>
                        <Button variant="ghost" size="icon">Open</Button>
                      </div>
                    ))}
                  </div>
                </section>
              ) : null}

              {activeTab === 'all' || activeTab === 'knowledge' ? (
                <section>
                  <h3 className="text-lg font-semibold flex items-center gap-2">
                    <BookOpen className="h-5 w-5" />
                    Knowledge ({results.knowledge.length})
                  </h3>
                  <div className="mt-3 space-y-2">
                    {results.knowledge.map((item) => (
                      <div key={item.id} className="flex items-center justify-between p-3 rounded-lg border hover:bg-accent/50">
                        <div>
                          <p className="font-medium">{item.title}</p>
                          <p className="text-sm text-muted-foreground">{item.collection}</p>
                        </div>
                        <Button variant="ghost" size="icon">Open</Button>
                      </div>
                    ))}
                  </div>
                </section>
              ) : null}

              {activeTab === 'all' || activeTab === 'agents' ? (
                <section>
                  <h3 className="text-lg font-semibold flex items-center gap-2">
                    <Bot className="h-5 w-5" />
                    Agents ({results.agents.length})
                  </h3>
                  <div className="mt-3 space-y-2">
                    {results.agents.map((agent) => (
                      <div key={agent.id} className="flex items-center justify-between p-3 rounded-lg border hover:bg-accent/50">
                        <div className="flex items-center gap-3">
                          <Bot className="h-5 w-5 text-primary" />
                          <div>
                            <p className="font-medium">{agent.name}</p>
                            <p className="text-sm text-muted-foreground">{agent.role}</p>
                          </div>
                        </div>
                        <span className={cn(
                          'px-2 py-0.5 text-xs rounded-full',
                          agent.status === 'enabled' && 'bg-green-100 text-green-700',
                          agent.status === 'disabled' && 'bg-gray-100 text-gray-700',
                        )}>
                          {agent.status}
                        </span>
                      </div>
                    ))}
                  </div>
                </section>
              ) : null}
            </div>
          )}

          {!query && !results && (
            <div className="mt-12 text-center text-muted-foreground">
              <SearchIcon className="h-16 w-16 mx-auto mb-4 opacity-30" />
              <h3 className="text-lg font-medium">Start searching</h3>
              <p className="mt-1">Type above to search across all your workspaces</p>
              <div className="mt-6 flex items-center justify-center gap-4 text-sm">
                <kbd className="px-2 py-1 bg-muted rounded">⌘</kbd>
                <span>+</span>
                <kbd className="px-2 py-1 bg-muted rounded">K</kbd>
                <span>to open search from anywhere</span>
              </div>
            </div>
          )}
        </CardContent>
      </Card>
    </div>
  );
}