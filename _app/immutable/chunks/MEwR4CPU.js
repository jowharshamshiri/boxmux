import"./DsnmJJEf.js";import"./8zndd0xi.js";import{f as b,s as n,a as x,b as f,d as s,r as a,n as v}from"./E9AOERj2.js";import{h as t}from"./Cc2oKZLy.js";const i={title:"Configuration Examples",description:"Complete BoxMux configurations for monitoring, development, server administration, containers, data display and multi-layout control panels"},{title:M,description:N}=i;var w=b('<p>Each example below is a complete configuration: save it to a file and run <code>boxmux &lt;file&gt;</code>. The scripts are written for <code>bash</code> on Linux; on macOS some commands (<code>free</code>, <code>ps --sort</code>, <code>ss</code>) differ, and on Windows scripts run in PowerShell unless the app sets <code>shell: bash</code>.</p> <p>The repository has more in <code>layouts/</code> (for example <code>showcase_menu.yaml</code>, <code>devops_control_center.yaml</code>, <code>chart_demo.yaml</code>, <code>table_demo.yaml</code>, <code>plugin_demo.yaml</code>) and <code>examples/</code> (<code>pty_states.yaml</code>, <code>ansi_colors.yaml</code>, and <code>live-panel/</code>, a panel driven by another program, described in <a href="/docs/live-control-panel">Drive BoxMux as a Live Control Panel</a>).</p> <h2>System Monitoring Dashboard</h2> <p>Live system statistics, a process table, and a menu whose output goes to a log box.</p> <pre class="language-yaml"><!></pre> <p>Notes:</p> <ul><li><code>$&#123;HOSTNAME:this machine&#125;</code> in the layout title uses the <code>HOSTNAME</code> environment variable if BoxMux can see it (shells often do not export it) and the text after the colon otherwise. The header box asks <code>hostname</code> at run time instead.</li> <li>The load box is a bar chart drawn from its script’s <code>label,value</code> output.</li> <li>“Interactive Shell” opens a terminal tab in the output box. Focus the box to type into it; close the tab (<code>×</code>) to end the shell.</li></ul> <h2>Development Dashboard</h2> <p>Project status, build and test commands with streamed output, and hot keys.</p> <pre class="language-yaml"><!></pre> <p>Notes:</p> <ul><li>Scripts run in the directory BoxMux was started from, so start it in the project directory.</li> <li><code>execution_mode: Thread</code> shows build and test output line by line. A failing build (non-zero exit status) turns the output box’s border red.</li> <li><code>hot_keys</code> maps F5 and F6 to the choices <code>build</code> and <code>test</code>; they work whichever box has the focus, unless that box is showing a running terminal (which receives the keys until Ctrl+] takes the focus out of it).</li></ul> <h2>Server Management Interface</h2> <p>Read-only checks in one area, and interactive tools (<code>htop</code>, a file manager, <code>ssh</code>) in terminal tabs.</p> <pre class="language-yaml"><!></pre> <p>Notes:</p> <ul><li><code>terminal_area</code> starts with a shell. The tools started from the menu open as further tabs in it; each tab is labelled with the choice (or with the title the program sets).</li> <li>Tab moves the focus from the menu to the terminal, and Ctrl+] back out of it; inside the terminal every other key, Tab and <code>q</code> included, goes to the program.</li></ul> <h2>Docker Container Manager</h2> <p>Container list, actions, Compose commands and a log stream.</p> <pre class="language-yaml"><!></pre> <p>Notes:</p> <ul><li><code>&#123;&#123;.Names&#125;&#125;</code> is Docker’s template syntax; BoxMux only substitutes <code>$&#123;...&#125;</code>, so it reaches Docker unchanged.</li> <li>“Follow Logs” keeps running in its own tab; close the tab to stop <code>docker compose logs</code>.</li> <li>Choice ids are unique across the whole configuration, which is why the Compose entries are prefixed.</li></ul> <h2>Data Visualization Dashboard</h2> <p>Charts and a table from static data, and a chart fed by a script.</p> <pre class="language-yaml"><!></pre> <p>Notes:</p> <ul><li><code>chart_data</code> and <code>table_data</code> are text. Charts take one <code>label,value</code> (or <code>label:value</code>, <code>label value</code>) per line; tables take CSV with a header row, or a JSON array of objects.</li> <li>Without <code>chart_data</code>, the chart is drawn from the output of the box’s script, which must print the same format.</li></ul> <h2>Multi-Layout DevOps Control</h2> <p>Two layouts, switched with F2 and F3 through the control socket.</p> <pre class="language-yaml"><!></pre> <p>Notes:</p> <ul><li>App-level <code>on_keypress</code> handlers run the <code>boxmux</code> command in the background. Scripts started by BoxMux have <code>BOXMUX_SOCKET</code> set, so <code>boxmux switch_active_layout</code> reaches this instance. The <code>boxmux</code> binary must be on <code>PATH</code>.</li> <li>A layout’s box scripts start the first time the layout is shown.</li> <li>The layout <code>title</code> is also the terminal window title.</li></ul> <h2>What These Examples Use</h2> <ul><li>Live output with <code>refresh_interval</code>, and streamed output with <code>execution_mode: Thread</code></li> <li>Interactive programs in terminal tabs with <code>execution_mode: Pty</code></li> <li>Output redirection to other boxes with <code>redirect_output</code></li> <li>Charts (<code>chart_type</code>, <code>chart_data</code>) and tables (<code>table_data</code>, <code>table_config</code>)</li> <li>Variables with defaults from the environment (<code>$&#123;NAME:default&#125;</code>)</li> <li>Keyboard shortcuts with <code>hot_keys</code> and <code>on_keypress</code></li> <li>Layout switching through the control socket</li></ul> <p>See the <a href="/docs/user-guide">User Guide</a> for how each feature works and the <a href="/docs/configuration">Configuration Reference</a> for every setting.</p>',1);function T(r){var u=w(),p=n(x(u),8),y=s(p);t(y,()=>`<code class="language-yaml"><span class="token comment"># system_monitor.yaml</span>
<span class="token key atrule">app</span><span class="token punctuation">:</span>
  <span class="token key atrule">layouts</span><span class="token punctuation">:</span>
    <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> <span class="token string">'main'</span>
      <span class="token key atrule">root</span><span class="token punctuation">:</span> <span class="token boolean important">true</span>
      <span class="token key atrule">title</span><span class="token punctuation">:</span> <span class="token string">'System Monitor - $&#123;HOSTNAME:this machine&#125;'</span>
      <span class="token key atrule">children</span><span class="token punctuation">:</span>
        <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> <span class="token string">'header'</span>
          <span class="token key atrule">position</span><span class="token punctuation">:</span> <span class="token punctuation">&#123;</span><span class="token key atrule">x1</span><span class="token punctuation">:</span> 0%<span class="token punctuation">,</span> <span class="token key atrule">y1</span><span class="token punctuation">:</span> 0%<span class="token punctuation">,</span> <span class="token key atrule">x2</span><span class="token punctuation">:</span> 100%<span class="token punctuation">,</span> <span class="token key atrule">y2</span><span class="token punctuation">:</span> 12%<span class="token punctuation">&#125;</span>
          <span class="token key atrule">border_color</span><span class="token punctuation">:</span> <span class="token string">'bright_cyan'</span>
          <span class="token key atrule">refresh_interval</span><span class="token punctuation">:</span> <span class="token number">1000</span>
          <span class="token key atrule">script</span><span class="token punctuation">:</span>
            <span class="token punctuation">-</span> echo "$(hostname) <span class="token punctuation">|</span> user $(whoami) <span class="token punctuation">|</span> $(date '+%Y<span class="token punctuation">-</span>%m<span class="token punctuation">-</span>%d %H<span class="token punctuation">:</span>%M<span class="token punctuation">:</span>%S')"

        <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> <span class="token string">'cpu_stats'</span>
          <span class="token key atrule">title</span><span class="token punctuation">:</span> <span class="token string">'Load'</span>
          <span class="token key atrule">position</span><span class="token punctuation">:</span> <span class="token punctuation">&#123;</span><span class="token key atrule">x1</span><span class="token punctuation">:</span> 0%<span class="token punctuation">,</span> <span class="token key atrule">y1</span><span class="token punctuation">:</span> 12%<span class="token punctuation">,</span> <span class="token key atrule">x2</span><span class="token punctuation">:</span> 33%<span class="token punctuation">,</span> <span class="token key atrule">y2</span><span class="token punctuation">:</span> 55%<span class="token punctuation">&#125;</span>
          <span class="token key atrule">border_color</span><span class="token punctuation">:</span> <span class="token string">'bright_green'</span>
          <span class="token key atrule">chart_type</span><span class="token punctuation">:</span> bar
          <span class="token key atrule">refresh_interval</span><span class="token punctuation">:</span> <span class="token number">2000</span>
          <span class="token key atrule">script</span><span class="token punctuation">:</span>
            <span class="token punctuation">-</span> awk '<span class="token punctuation">&#123;</span>print "1 min<span class="token punctuation">,</span>" $1; print "5 min<span class="token punctuation">,</span>" $2; print "15 min<span class="token punctuation">,</span>" $3<span class="token punctuation">&#125;</span>' /proc/loadavg

        <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> <span class="token string">'memory_stats'</span>
          <span class="token key atrule">title</span><span class="token punctuation">:</span> <span class="token string">'Memory'</span>
          <span class="token key atrule">position</span><span class="token punctuation">:</span> <span class="token punctuation">&#123;</span><span class="token key atrule">x1</span><span class="token punctuation">:</span> 33%<span class="token punctuation">,</span> <span class="token key atrule">y1</span><span class="token punctuation">:</span> 12%<span class="token punctuation">,</span> <span class="token key atrule">x2</span><span class="token punctuation">:</span> 66%<span class="token punctuation">,</span> <span class="token key atrule">y2</span><span class="token punctuation">:</span> 55%<span class="token punctuation">&#125;</span>
          <span class="token key atrule">border_color</span><span class="token punctuation">:</span> <span class="token string">'bright_blue'</span>
          <span class="token key atrule">refresh_interval</span><span class="token punctuation">:</span> <span class="token number">2000</span>
          <span class="token key atrule">script</span><span class="token punctuation">:</span>
            <span class="token punctuation">-</span> free <span class="token punctuation">-</span>h

        <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> <span class="token string">'disk_stats'</span>
          <span class="token key atrule">title</span><span class="token punctuation">:</span> <span class="token string">'Disks'</span>
          <span class="token key atrule">position</span><span class="token punctuation">:</span> <span class="token punctuation">&#123;</span><span class="token key atrule">x1</span><span class="token punctuation">:</span> 66%<span class="token punctuation">,</span> <span class="token key atrule">y1</span><span class="token punctuation">:</span> 12%<span class="token punctuation">,</span> <span class="token key atrule">x2</span><span class="token punctuation">:</span> 100%<span class="token punctuation">,</span> <span class="token key atrule">y2</span><span class="token punctuation">:</span> 55%<span class="token punctuation">&#125;</span>
          <span class="token key atrule">border_color</span><span class="token punctuation">:</span> <span class="token string">'bright_magenta'</span>
          <span class="token key atrule">refresh_interval</span><span class="token punctuation">:</span> <span class="token number">10000</span>
          <span class="token key atrule">script</span><span class="token punctuation">:</span>
            <span class="token punctuation">-</span> df <span class="token punctuation">-</span>h <span class="token punctuation">|</span> grep <span class="token punctuation">-</span>E '^(Filesystem<span class="token punctuation">|</span>/dev/)'

        <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> <span class="token string">'control_panel'</span>
          <span class="token key atrule">title</span><span class="token punctuation">:</span> <span class="token string">'Actions'</span>
          <span class="token key atrule">position</span><span class="token punctuation">:</span> <span class="token punctuation">&#123;</span><span class="token key atrule">x1</span><span class="token punctuation">:</span> 0%<span class="token punctuation">,</span> <span class="token key atrule">y1</span><span class="token punctuation">:</span> 55%<span class="token punctuation">,</span> <span class="token key atrule">x2</span><span class="token punctuation">:</span> 30%<span class="token punctuation">,</span> <span class="token key atrule">y2</span><span class="token punctuation">:</span> 100%<span class="token punctuation">&#125;</span>
          <span class="token key atrule">border_color</span><span class="token punctuation">:</span> <span class="token string">'bright_yellow'</span>
          <span class="token key atrule">tab_order</span><span class="token punctuation">:</span> <span class="token number">1</span>
          <span class="token key atrule">choices</span><span class="token punctuation">:</span>
            <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> <span class="token string">'system_info'</span>
              <span class="token key atrule">content</span><span class="token punctuation">:</span> <span class="token string">'System Info'</span>
              <span class="token key atrule">script</span><span class="token punctuation">:</span>
                <span class="token punctuation">-</span> <span class="token string">'echo "System: $(uname -a)"'</span>
                <span class="token punctuation">-</span> <span class="token string">'echo "Uptime: $(uptime)"'</span>
              <span class="token key atrule">redirect_output</span><span class="token punctuation">:</span> <span class="token string">'log_output'</span>
            <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> <span class="token string">'top_memory'</span>
              <span class="token key atrule">content</span><span class="token punctuation">:</span> <span class="token string">'Top Memory Users'</span>
              <span class="token key atrule">script</span><span class="token punctuation">:</span>
                <span class="token punctuation">-</span> ps <span class="token punctuation">-</span>eo pid<span class="token punctuation">,</span>pmem<span class="token punctuation">,</span>comm <span class="token punctuation">-</span><span class="token punctuation">-</span>sort=<span class="token punctuation">-</span>pmem <span class="token punctuation">|</span> head <span class="token punctuation">-</span>n 10
              <span class="token key atrule">redirect_output</span><span class="token punctuation">:</span> <span class="token string">'log_output'</span>
            <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> <span class="token string">'shell'</span>
              <span class="token key atrule">content</span><span class="token punctuation">:</span> <span class="token string">'Interactive Shell'</span>
              <span class="token key atrule">execution_mode</span><span class="token punctuation">:</span> Pty
              <span class="token key atrule">script</span><span class="token punctuation">:</span> <span class="token punctuation">[</span><span class="token string">'bash'</span><span class="token punctuation">]</span>
              <span class="token key atrule">redirect_output</span><span class="token punctuation">:</span> <span class="token string">'log_output'</span>

        <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> <span class="token string">'log_output'</span>
          <span class="token key atrule">title</span><span class="token punctuation">:</span> <span class="token string">'Output'</span>
          <span class="token key atrule">position</span><span class="token punctuation">:</span> <span class="token punctuation">&#123;</span><span class="token key atrule">x1</span><span class="token punctuation">:</span> 30%<span class="token punctuation">,</span> <span class="token key atrule">y1</span><span class="token punctuation">:</span> 55%<span class="token punctuation">,</span> <span class="token key atrule">x2</span><span class="token punctuation">:</span> 100%<span class="token punctuation">,</span> <span class="token key atrule">y2</span><span class="token punctuation">:</span> 100%<span class="token punctuation">&#125;</span>
          <span class="token key atrule">border_color</span><span class="token punctuation">:</span> <span class="token string">'bright_white'</span>
          <span class="token key atrule">content</span><span class="token punctuation">:</span> <span class="token string">'Action output will appear here'</span>
          <span class="token key atrule">auto_scroll_bottom</span><span class="token punctuation">:</span> <span class="token boolean important">true</span></code>`),a(p);var e=n(p,10),d=s(e);t(d,()=>`<code class="language-yaml"><span class="token comment"># dev_dashboard.yaml</span>
<span class="token key atrule">app</span><span class="token punctuation">:</span>
  <span class="token key atrule">variables</span><span class="token punctuation">:</span>
    <span class="token key atrule">PROJECT_NAME</span><span class="token punctuation">:</span> <span class="token string">"My Project"</span>
  <span class="token key atrule">hot_keys</span><span class="token punctuation">:</span>
    <span class="token key atrule">F5</span><span class="token punctuation">:</span> <span class="token string">'build'</span>
    <span class="token key atrule">F6</span><span class="token punctuation">:</span> <span class="token string">'test'</span>
  <span class="token key atrule">layouts</span><span class="token punctuation">:</span>
    <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> <span class="token string">'main'</span>
      <span class="token key atrule">root</span><span class="token punctuation">:</span> <span class="token boolean important">true</span>
      <span class="token key atrule">title</span><span class="token punctuation">:</span> <span class="token string">'$&#123;PROJECT_NAME&#125;'</span>
      <span class="token key atrule">children</span><span class="token punctuation">:</span>
        <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> <span class="token string">'header'</span>
          <span class="token key atrule">position</span><span class="token punctuation">:</span> <span class="token punctuation">&#123;</span><span class="token key atrule">x1</span><span class="token punctuation">:</span> 0%<span class="token punctuation">,</span> <span class="token key atrule">y1</span><span class="token punctuation">:</span> 0%<span class="token punctuation">,</span> <span class="token key atrule">x2</span><span class="token punctuation">:</span> 100%<span class="token punctuation">,</span> <span class="token key atrule">y2</span><span class="token punctuation">:</span> 10%<span class="token punctuation">&#125;</span>
          <span class="token key atrule">border_color</span><span class="token punctuation">:</span> <span class="token string">'bright_cyan'</span>
          <span class="token key atrule">refresh_interval</span><span class="token punctuation">:</span> <span class="token number">5000</span>
          <span class="token key atrule">script</span><span class="token punctuation">:</span>
            <span class="token punctuation">-</span> echo "$<span class="token punctuation">&#123;</span>PROJECT_NAME<span class="token punctuation">&#125;</span> <span class="token punctuation">-</span> branch $(git rev<span class="token punctuation">-</span>parse <span class="token punctuation">-</span><span class="token punctuation">-</span>abbrev<span class="token punctuation">-</span>ref HEAD 2<span class="token punctuation">></span>/dev/null <span class="token punctuation">|</span><span class="token punctuation">|</span> echo 'none')"

        <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> <span class="token string">'git_status'</span>
          <span class="token key atrule">title</span><span class="token punctuation">:</span> <span class="token string">'Git Status'</span>
          <span class="token key atrule">position</span><span class="token punctuation">:</span> <span class="token punctuation">&#123;</span><span class="token key atrule">x1</span><span class="token punctuation">:</span> 0%<span class="token punctuation">,</span> <span class="token key atrule">y1</span><span class="token punctuation">:</span> 10%<span class="token punctuation">,</span> <span class="token key atrule">x2</span><span class="token punctuation">:</span> 30%<span class="token punctuation">,</span> <span class="token key atrule">y2</span><span class="token punctuation">:</span> 50%<span class="token punctuation">&#125;</span>
          <span class="token key atrule">border_color</span><span class="token punctuation">:</span> <span class="token string">'bright_green'</span>
          <span class="token key atrule">refresh_interval</span><span class="token punctuation">:</span> <span class="token number">3000</span>
          <span class="token key atrule">script</span><span class="token punctuation">:</span>
            <span class="token punctuation">-</span> git status <span class="token punctuation">-</span><span class="token punctuation">-</span>porcelain <span class="token punctuation">|</span> head <span class="token punctuation">-</span>n 20
            <span class="token punctuation">-</span> echo "<span class="token punctuation">---</span>"
            <span class="token punctuation">-</span> git log <span class="token punctuation">-</span><span class="token punctuation">-</span>oneline <span class="token punctuation">-</span><span class="token number">5</span>

        <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> <span class="token string">'actions'</span>
          <span class="token key atrule">title</span><span class="token punctuation">:</span> <span class="token string">'Actions (F5 build, F6 test)'</span>
          <span class="token key atrule">position</span><span class="token punctuation">:</span> <span class="token punctuation">&#123;</span><span class="token key atrule">x1</span><span class="token punctuation">:</span> 30%<span class="token punctuation">,</span> <span class="token key atrule">y1</span><span class="token punctuation">:</span> 10%<span class="token punctuation">,</span> <span class="token key atrule">x2</span><span class="token punctuation">:</span> 60%<span class="token punctuation">,</span> <span class="token key atrule">y2</span><span class="token punctuation">:</span> 50%<span class="token punctuation">&#125;</span>
          <span class="token key atrule">border_color</span><span class="token punctuation">:</span> <span class="token string">'bright_yellow'</span>
          <span class="token key atrule">tab_order</span><span class="token punctuation">:</span> <span class="token number">1</span>
          <span class="token key atrule">choices</span><span class="token punctuation">:</span>
            <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> <span class="token string">'build'</span>
              <span class="token key atrule">content</span><span class="token punctuation">:</span> <span class="token string">'Build'</span>
              <span class="token key atrule">script</span><span class="token punctuation">:</span> <span class="token punctuation">[</span><span class="token string">'npm run build 2>&amp;1'</span><span class="token punctuation">]</span>
              <span class="token key atrule">execution_mode</span><span class="token punctuation">:</span> Thread
              <span class="token key atrule">redirect_output</span><span class="token punctuation">:</span> <span class="token string">'build_log'</span>
            <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> <span class="token string">'test'</span>
              <span class="token key atrule">content</span><span class="token punctuation">:</span> <span class="token string">'Run Tests'</span>
              <span class="token key atrule">script</span><span class="token punctuation">:</span> <span class="token punctuation">[</span><span class="token string">'npm test 2>&amp;1'</span><span class="token punctuation">]</span>
              <span class="token key atrule">execution_mode</span><span class="token punctuation">:</span> Thread
              <span class="token key atrule">redirect_output</span><span class="token punctuation">:</span> <span class="token string">'test_log'</span>
            <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> <span class="token string">'install'</span>
              <span class="token key atrule">content</span><span class="token punctuation">:</span> <span class="token string">'Install Dependencies'</span>
              <span class="token key atrule">script</span><span class="token punctuation">:</span> <span class="token punctuation">[</span><span class="token string">'npm install 2>&amp;1'</span><span class="token punctuation">]</span>
              <span class="token key atrule">execution_mode</span><span class="token punctuation">:</span> Thread
              <span class="token key atrule">redirect_output</span><span class="token punctuation">:</span> <span class="token string">'build_log'</span>
            <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> <span class="token string">'dev_server'</span>
              <span class="token key atrule">content</span><span class="token punctuation">:</span> <span class="token string">'Start Dev Server'</span>
              <span class="token key atrule">script</span><span class="token punctuation">:</span> <span class="token punctuation">[</span><span class="token string">'npm run dev'</span><span class="token punctuation">]</span>
              <span class="token key atrule">execution_mode</span><span class="token punctuation">:</span> Pty
              <span class="token key atrule">redirect_output</span><span class="token punctuation">:</span> <span class="token string">'test_log'</span>

        <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> <span class="token string">'package_info'</span>
          <span class="token key atrule">title</span><span class="token punctuation">:</span> <span class="token string">'Package'</span>
          <span class="token key atrule">position</span><span class="token punctuation">:</span> <span class="token punctuation">&#123;</span><span class="token key atrule">x1</span><span class="token punctuation">:</span> 60%<span class="token punctuation">,</span> <span class="token key atrule">y1</span><span class="token punctuation">:</span> 10%<span class="token punctuation">,</span> <span class="token key atrule">x2</span><span class="token punctuation">:</span> 100%<span class="token punctuation">,</span> <span class="token key atrule">y2</span><span class="token punctuation">:</span> 50%<span class="token punctuation">&#125;</span>
          <span class="token key atrule">border_color</span><span class="token punctuation">:</span> <span class="token string">'bright_blue'</span>
          <span class="token key atrule">refresh_interval</span><span class="token punctuation">:</span> <span class="token number">10000</span>
          <span class="token key atrule">script</span><span class="token punctuation">:</span>
            <span class="token punctuation">-</span> <span class="token punctuation">|</span><span class="token scalar string">
              if [ -f package.json ]; then
                echo "Dependencies:"
                jq -r '.dependencies // &#123;&#125; | keys[]' package.json | head -n 10
                echo ""
                echo "Scripts:"
                jq -r '.scripts // &#123;&#125; | keys[]' package.json
              else
                echo "No package.json in $(pwd)"
              fi</span>

        <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> <span class="token string">'build_log'</span>
          <span class="token key atrule">title</span><span class="token punctuation">:</span> <span class="token string">'Build Output'</span>
          <span class="token key atrule">position</span><span class="token punctuation">:</span> <span class="token punctuation">&#123;</span><span class="token key atrule">x1</span><span class="token punctuation">:</span> 0%<span class="token punctuation">,</span> <span class="token key atrule">y1</span><span class="token punctuation">:</span> 50%<span class="token punctuation">,</span> <span class="token key atrule">x2</span><span class="token punctuation">:</span> 50%<span class="token punctuation">,</span> <span class="token key atrule">y2</span><span class="token punctuation">:</span> 90%<span class="token punctuation">&#125;</span>
          <span class="token key atrule">border_color</span><span class="token punctuation">:</span> <span class="token string">'bright_magenta'</span>
          <span class="token key atrule">content</span><span class="token punctuation">:</span> <span class="token string">'Build output will appear here'</span>
          <span class="token key atrule">auto_scroll_bottom</span><span class="token punctuation">:</span> <span class="token boolean important">true</span>

        <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> <span class="token string">'test_log'</span>
          <span class="token key atrule">title</span><span class="token punctuation">:</span> <span class="token string">'Test Results'</span>
          <span class="token key atrule">position</span><span class="token punctuation">:</span> <span class="token punctuation">&#123;</span><span class="token key atrule">x1</span><span class="token punctuation">:</span> 50%<span class="token punctuation">,</span> <span class="token key atrule">y1</span><span class="token punctuation">:</span> 50%<span class="token punctuation">,</span> <span class="token key atrule">x2</span><span class="token punctuation">:</span> 100%<span class="token punctuation">,</span> <span class="token key atrule">y2</span><span class="token punctuation">:</span> 90%<span class="token punctuation">&#125;</span>
          <span class="token key atrule">border_color</span><span class="token punctuation">:</span> <span class="token string">'bright_red'</span>
          <span class="token key atrule">content</span><span class="token punctuation">:</span> <span class="token string">'Test results will appear here'</span>
          <span class="token key atrule">auto_scroll_bottom</span><span class="token punctuation">:</span> <span class="token boolean important">true</span>

        <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> <span class="token string">'footer'</span>
          <span class="token key atrule">position</span><span class="token punctuation">:</span> <span class="token punctuation">&#123;</span><span class="token key atrule">x1</span><span class="token punctuation">:</span> 0%<span class="token punctuation">,</span> <span class="token key atrule">y1</span><span class="token punctuation">:</span> 90%<span class="token punctuation">,</span> <span class="token key atrule">x2</span><span class="token punctuation">:</span> 100%<span class="token punctuation">,</span> <span class="token key atrule">y2</span><span class="token punctuation">:</span> 100%<span class="token punctuation">&#125;</span>
          <span class="token key atrule">border_color</span><span class="token punctuation">:</span> <span class="token string">'bright_black'</span>
          <span class="token key atrule">refresh_interval</span><span class="token punctuation">:</span> <span class="token number">60000</span>
          <span class="token key atrule">script</span><span class="token punctuation">:</span>
            <span class="token punctuation">-</span> echo "Node $(node <span class="token punctuation">-</span><span class="token punctuation">-</span>version 2<span class="token punctuation">></span>/dev/null <span class="token punctuation">|</span><span class="token punctuation">|</span> echo 'not found') <span class="token punctuation">|</span> npm $(npm <span class="token punctuation">-</span><span class="token punctuation">-</span>version 2<span class="token punctuation">></span>/dev/null <span class="token punctuation">|</span><span class="token punctuation">|</span> echo 'not found')"</code>`),a(e);var o=n(e,10),g=s(o);t(g,()=>`<code class="language-yaml"><span class="token comment"># server_admin.yaml</span>
<span class="token key atrule">app</span><span class="token punctuation">:</span>
  <span class="token key atrule">variables</span><span class="token punctuation">:</span>
    <span class="token key atrule">SERVER</span><span class="token punctuation">:</span> <span class="token string">"192.168.1.100"</span>
    <span class="token key atrule">ADMIN_USER</span><span class="token punctuation">:</span> <span class="token string">"admin"</span>
  <span class="token key atrule">layouts</span><span class="token punctuation">:</span>
    <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> <span class="token string">'main'</span>
      <span class="token key atrule">root</span><span class="token punctuation">:</span> <span class="token boolean important">true</span>
      <span class="token key atrule">title</span><span class="token punctuation">:</span> <span class="token string">'Server Admin - $&#123;SERVER&#125;'</span>
      <span class="token key atrule">children</span><span class="token punctuation">:</span>
        <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> <span class="token string">'server_menu'</span>
          <span class="token key atrule">title</span><span class="token punctuation">:</span> <span class="token string">'Server Actions'</span>
          <span class="token key atrule">position</span><span class="token punctuation">:</span> <span class="token punctuation">&#123;</span><span class="token key atrule">x1</span><span class="token punctuation">:</span> 0%<span class="token punctuation">,</span> <span class="token key atrule">y1</span><span class="token punctuation">:</span> 0%<span class="token punctuation">,</span> <span class="token key atrule">x2</span><span class="token punctuation">:</span> 25%<span class="token punctuation">,</span> <span class="token key atrule">y2</span><span class="token punctuation">:</span> 100%<span class="token punctuation">&#125;</span>
          <span class="token key atrule">border_color</span><span class="token punctuation">:</span> <span class="token string">'bright_green'</span>
          <span class="token key atrule">tab_order</span><span class="token punctuation">:</span> <span class="token number">1</span>
          <span class="token key atrule">choices</span><span class="token punctuation">:</span>
            <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> <span class="token string">'status'</span>
              <span class="token key atrule">content</span><span class="token punctuation">:</span> <span class="token string">'System Status'</span>
              <span class="token key atrule">script</span><span class="token punctuation">:</span>
                <span class="token punctuation">-</span> uptime
                <span class="token punctuation">-</span> free <span class="token punctuation">-</span>h
                <span class="token punctuation">-</span> df <span class="token punctuation">-</span>h
              <span class="token key atrule">redirect_output</span><span class="token punctuation">:</span> <span class="token string">'main_output'</span>
            <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> <span class="token string">'process_monitor'</span>
              <span class="token key atrule">content</span><span class="token punctuation">:</span> <span class="token string">'Process Monitor'</span>
              <span class="token key atrule">execution_mode</span><span class="token punctuation">:</span> Pty
              <span class="token key atrule">script</span><span class="token punctuation">:</span> <span class="token punctuation">[</span><span class="token string">'htop'</span><span class="token punctuation">]</span>
              <span class="token key atrule">redirect_output</span><span class="token punctuation">:</span> <span class="token string">'terminal_area'</span>
            <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> <span class="token string">'file_manager'</span>
              <span class="token key atrule">content</span><span class="token punctuation">:</span> <span class="token string">'File Manager'</span>
              <span class="token key atrule">execution_mode</span><span class="token punctuation">:</span> Pty
              <span class="token key atrule">script</span><span class="token punctuation">:</span> <span class="token punctuation">[</span><span class="token string">'ranger'</span><span class="token punctuation">]</span>
              <span class="token key atrule">redirect_output</span><span class="token punctuation">:</span> <span class="token string">'terminal_area'</span>
            <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> <span class="token string">'network'</span>
              <span class="token key atrule">content</span><span class="token punctuation">:</span> <span class="token string">'Listening Ports'</span>
              <span class="token key atrule">script</span><span class="token punctuation">:</span> <span class="token punctuation">[</span><span class="token string">'ss -tuln'</span><span class="token punctuation">]</span>
              <span class="token key atrule">redirect_output</span><span class="token punctuation">:</span> <span class="token string">'main_output'</span>
            <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> <span class="token string">'ssh_remote'</span>
              <span class="token key atrule">content</span><span class="token punctuation">:</span> <span class="token string">'SSH to $&#123;SERVER&#125;'</span>
              <span class="token key atrule">execution_mode</span><span class="token punctuation">:</span> Pty
              <span class="token key atrule">script</span><span class="token punctuation">:</span> <span class="token punctuation">[</span><span class="token string">'ssh $&#123;ADMIN_USER&#125;@$&#123;SERVER&#125;'</span><span class="token punctuation">]</span>
              <span class="token key atrule">redirect_output</span><span class="token punctuation">:</span> <span class="token string">'terminal_area'</span>
            <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> <span class="token string">'services'</span>
              <span class="token key atrule">content</span><span class="token punctuation">:</span> <span class="token string">'Failed Services'</span>
              <span class="token key atrule">script</span><span class="token punctuation">:</span> <span class="token punctuation">[</span><span class="token string">'systemctl --failed --no-pager'</span><span class="token punctuation">]</span>
              <span class="token key atrule">redirect_output</span><span class="token punctuation">:</span> <span class="token string">'main_output'</span>

        <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> <span class="token string">'main_output'</span>
          <span class="token key atrule">title</span><span class="token punctuation">:</span> <span class="token string">'Command Output'</span>
          <span class="token key atrule">position</span><span class="token punctuation">:</span> <span class="token punctuation">&#123;</span><span class="token key atrule">x1</span><span class="token punctuation">:</span> 25%<span class="token punctuation">,</span> <span class="token key atrule">y1</span><span class="token punctuation">:</span> 0%<span class="token punctuation">,</span> <span class="token key atrule">x2</span><span class="token punctuation">:</span> 60%<span class="token punctuation">,</span> <span class="token key atrule">y2</span><span class="token punctuation">:</span> 100%<span class="token punctuation">&#125;</span>
          <span class="token key atrule">border_color</span><span class="token punctuation">:</span> <span class="token string">'bright_blue'</span>
          <span class="token key atrule">content</span><span class="token punctuation">:</span> <span class="token string">'Select an action to see its output'</span>

        <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> <span class="token string">'terminal_area'</span>
          <span class="token key atrule">title</span><span class="token punctuation">:</span> <span class="token string">'Terminal'</span>
          <span class="token key atrule">position</span><span class="token punctuation">:</span> <span class="token punctuation">&#123;</span><span class="token key atrule">x1</span><span class="token punctuation">:</span> 60%<span class="token punctuation">,</span> <span class="token key atrule">y1</span><span class="token punctuation">:</span> 0%<span class="token punctuation">,</span> <span class="token key atrule">x2</span><span class="token punctuation">:</span> 100%<span class="token punctuation">,</span> <span class="token key atrule">y2</span><span class="token punctuation">:</span> 80%<span class="token punctuation">&#125;</span>
          <span class="token key atrule">border_color</span><span class="token punctuation">:</span> <span class="token string">'bright_cyan'</span>
          <span class="token key atrule">tab_order</span><span class="token punctuation">:</span> <span class="token number">2</span>
          <span class="token key atrule">execution_mode</span><span class="token punctuation">:</span> Pty
          <span class="token key atrule">script</span><span class="token punctuation">:</span> <span class="token punctuation">[</span><span class="token string">'bash'</span><span class="token punctuation">]</span>

        <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> <span class="token string">'system_info'</span>
          <span class="token key atrule">title</span><span class="token punctuation">:</span> <span class="token string">'Live Stats'</span>
          <span class="token key atrule">position</span><span class="token punctuation">:</span> <span class="token punctuation">&#123;</span><span class="token key atrule">x1</span><span class="token punctuation">:</span> 60%<span class="token punctuation">,</span> <span class="token key atrule">y1</span><span class="token punctuation">:</span> 80%<span class="token punctuation">,</span> <span class="token key atrule">x2</span><span class="token punctuation">:</span> 100%<span class="token punctuation">,</span> <span class="token key atrule">y2</span><span class="token punctuation">:</span> 100%<span class="token punctuation">&#125;</span>
          <span class="token key atrule">border_color</span><span class="token punctuation">:</span> <span class="token string">'bright_yellow'</span>
          <span class="token key atrule">refresh_interval</span><span class="token punctuation">:</span> <span class="token number">2000</span>
          <span class="token key atrule">script</span><span class="token punctuation">:</span>
            <span class="token punctuation">-</span> <span class="token punctuation">|</span><span class="token scalar string">
              echo "Load: $(cut -d' ' -f1-3 /proc/loadavg)"
              echo "Memory: $(free | awk '/^Mem:/ &#123;printf "%.1f%%", $3/$2*100&#125;')"
              echo "Disk /: $(df / | awk 'NR==2 &#123;print $5&#125;')"</span></code>`),a(o);var c=n(o,10),m=s(c);t(m,()=>`<code class="language-yaml"><span class="token comment"># docker_manager.yaml</span>
<span class="token key atrule">app</span><span class="token punctuation">:</span>
  <span class="token key atrule">layouts</span><span class="token punctuation">:</span>
    <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> <span class="token string">'main'</span>
      <span class="token key atrule">root</span><span class="token punctuation">:</span> <span class="token boolean important">true</span>
      <span class="token key atrule">title</span><span class="token punctuation">:</span> <span class="token string">'Docker Manager'</span>
      <span class="token key atrule">children</span><span class="token punctuation">:</span>
        <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> <span class="token string">'header'</span>
          <span class="token key atrule">position</span><span class="token punctuation">:</span> <span class="token punctuation">&#123;</span><span class="token key atrule">x1</span><span class="token punctuation">:</span> 0%<span class="token punctuation">,</span> <span class="token key atrule">y1</span><span class="token punctuation">:</span> 0%<span class="token punctuation">,</span> <span class="token key atrule">x2</span><span class="token punctuation">:</span> 100%<span class="token punctuation">,</span> <span class="token key atrule">y2</span><span class="token punctuation">:</span> 10%<span class="token punctuation">&#125;</span>
          <span class="token key atrule">border_color</span><span class="token punctuation">:</span> <span class="token string">'bright_blue'</span>
          <span class="token key atrule">content</span><span class="token punctuation">:</span> <span class="token string">'Docker Manager - host $&#123;DOCKER_HOST:local socket&#125;'</span>

        <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> <span class="token string">'container_list'</span>
          <span class="token key atrule">title</span><span class="token punctuation">:</span> <span class="token string">'Running Containers'</span>
          <span class="token key atrule">position</span><span class="token punctuation">:</span> <span class="token punctuation">&#123;</span><span class="token key atrule">x1</span><span class="token punctuation">:</span> 0%<span class="token punctuation">,</span> <span class="token key atrule">y1</span><span class="token punctuation">:</span> 10%<span class="token punctuation">,</span> <span class="token key atrule">x2</span><span class="token punctuation">:</span> 40%<span class="token punctuation">,</span> <span class="token key atrule">y2</span><span class="token punctuation">:</span> 100%<span class="token punctuation">&#125;</span>
          <span class="token key atrule">border_color</span><span class="token punctuation">:</span> <span class="token string">'bright_green'</span>
          <span class="token key atrule">refresh_interval</span><span class="token punctuation">:</span> <span class="token number">3000</span>
          <span class="token key atrule">script</span><span class="token punctuation">:</span>
            <span class="token punctuation">-</span> docker ps <span class="token punctuation">-</span><span class="token punctuation">-</span>format 'table <span class="token punctuation">&#123;</span><span class="token punctuation">&#123;</span>.Names<span class="token punctuation">&#125;</span><span class="token punctuation">&#125;</span>&#92;t<span class="token punctuation">&#123;</span><span class="token punctuation">&#123;</span>.Status<span class="token punctuation">&#125;</span><span class="token punctuation">&#125;</span>&#92;t<span class="token punctuation">&#123;</span><span class="token punctuation">&#123;</span>.Ports<span class="token punctuation">&#125;</span><span class="token punctuation">&#125;</span>'

        <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> <span class="token string">'container_actions'</span>
          <span class="token key atrule">title</span><span class="token punctuation">:</span> <span class="token string">'Containers'</span>
          <span class="token key atrule">position</span><span class="token punctuation">:</span> <span class="token punctuation">&#123;</span><span class="token key atrule">x1</span><span class="token punctuation">:</span> 40%<span class="token punctuation">,</span> <span class="token key atrule">y1</span><span class="token punctuation">:</span> 10%<span class="token punctuation">,</span> <span class="token key atrule">x2</span><span class="token punctuation">:</span> 60%<span class="token punctuation">,</span> <span class="token key atrule">y2</span><span class="token punctuation">:</span> 55%<span class="token punctuation">&#125;</span>
          <span class="token key atrule">border_color</span><span class="token punctuation">:</span> <span class="token string">'bright_yellow'</span>
          <span class="token key atrule">tab_order</span><span class="token punctuation">:</span> <span class="token number">1</span>
          <span class="token key atrule">choices</span><span class="token punctuation">:</span>
            <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> <span class="token string">'list_all'</span>
              <span class="token key atrule">content</span><span class="token punctuation">:</span> <span class="token string">'List All'</span>
              <span class="token key atrule">script</span><span class="token punctuation">:</span> <span class="token punctuation">[</span><span class="token string">'docker ps -a'</span><span class="token punctuation">]</span>
              <span class="token key atrule">redirect_output</span><span class="token punctuation">:</span> <span class="token string">'docker_output'</span>
            <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> <span class="token string">'stats'</span>
              <span class="token key atrule">content</span><span class="token punctuation">:</span> <span class="token string">'Stats'</span>
              <span class="token key atrule">script</span><span class="token punctuation">:</span> <span class="token punctuation">[</span><span class="token string">'docker stats --no-stream'</span><span class="token punctuation">]</span>
              <span class="token key atrule">redirect_output</span><span class="token punctuation">:</span> <span class="token string">'docker_output'</span>
            <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> <span class="token string">'images'</span>
              <span class="token key atrule">content</span><span class="token punctuation">:</span> <span class="token string">'Images'</span>
              <span class="token key atrule">script</span><span class="token punctuation">:</span> <span class="token punctuation">[</span><span class="token string">'docker images'</span><span class="token punctuation">]</span>
              <span class="token key atrule">redirect_output</span><span class="token punctuation">:</span> <span class="token string">'docker_output'</span>
            <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> <span class="token string">'prune'</span>
              <span class="token key atrule">content</span><span class="token punctuation">:</span> <span class="token string">'Clean Up'</span>
              <span class="token key atrule">script</span><span class="token punctuation">:</span>
                <span class="token punctuation">-</span> docker system prune <span class="token punctuation">-</span>f 2<span class="token punctuation">></span><span class="token important">&amp;1</span>
                <span class="token punctuation">-</span> docker image prune <span class="token punctuation">-</span>f 2<span class="token punctuation">></span><span class="token important">&amp;1</span>
              <span class="token key atrule">execution_mode</span><span class="token punctuation">:</span> Thread
              <span class="token key atrule">redirect_output</span><span class="token punctuation">:</span> <span class="token string">'docker_output'</span>
            <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> <span class="token string">'disk'</span>
              <span class="token key atrule">content</span><span class="token punctuation">:</span> <span class="token string">'Disk Usage'</span>
              <span class="token key atrule">script</span><span class="token punctuation">:</span> <span class="token punctuation">[</span><span class="token string">'docker system df'</span><span class="token punctuation">]</span>
              <span class="token key atrule">redirect_output</span><span class="token punctuation">:</span> <span class="token string">'docker_output'</span>

        <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> <span class="token string">'docker_compose'</span>
          <span class="token key atrule">title</span><span class="token punctuation">:</span> <span class="token string">'Compose'</span>
          <span class="token key atrule">position</span><span class="token punctuation">:</span> <span class="token punctuation">&#123;</span><span class="token key atrule">x1</span><span class="token punctuation">:</span> 40%<span class="token punctuation">,</span> <span class="token key atrule">y1</span><span class="token punctuation">:</span> 55%<span class="token punctuation">,</span> <span class="token key atrule">x2</span><span class="token punctuation">:</span> 60%<span class="token punctuation">,</span> <span class="token key atrule">y2</span><span class="token punctuation">:</span> 100%<span class="token punctuation">&#125;</span>
          <span class="token key atrule">border_color</span><span class="token punctuation">:</span> <span class="token string">'bright_magenta'</span>
          <span class="token key atrule">tab_order</span><span class="token punctuation">:</span> <span class="token number">2</span>
          <span class="token key atrule">choices</span><span class="token punctuation">:</span>
            <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> <span class="token string">'compose_up'</span>
              <span class="token key atrule">content</span><span class="token punctuation">:</span> <span class="token string">'Up'</span>
              <span class="token key atrule">script</span><span class="token punctuation">:</span> <span class="token punctuation">[</span><span class="token string">'docker compose up -d 2>&amp;1'</span><span class="token punctuation">]</span>
              <span class="token key atrule">execution_mode</span><span class="token punctuation">:</span> Thread
              <span class="token key atrule">redirect_output</span><span class="token punctuation">:</span> <span class="token string">'docker_output'</span>
            <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> <span class="token string">'compose_down'</span>
              <span class="token key atrule">content</span><span class="token punctuation">:</span> <span class="token string">'Down'</span>
              <span class="token key atrule">script</span><span class="token punctuation">:</span> <span class="token punctuation">[</span><span class="token string">'docker compose down 2>&amp;1'</span><span class="token punctuation">]</span>
              <span class="token key atrule">redirect_output</span><span class="token punctuation">:</span> <span class="token string">'docker_output'</span>
            <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> <span class="token string">'compose_ps'</span>
              <span class="token key atrule">content</span><span class="token punctuation">:</span> <span class="token string">'Status'</span>
              <span class="token key atrule">script</span><span class="token punctuation">:</span> <span class="token punctuation">[</span><span class="token string">'docker compose ps'</span><span class="token punctuation">]</span>
              <span class="token key atrule">redirect_output</span><span class="token punctuation">:</span> <span class="token string">'docker_output'</span>
            <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> <span class="token string">'compose_logs'</span>
              <span class="token key atrule">content</span><span class="token punctuation">:</span> <span class="token string">'Follow Logs'</span>
              <span class="token key atrule">script</span><span class="token punctuation">:</span> <span class="token punctuation">[</span><span class="token string">'docker compose logs --tail=50 -f'</span><span class="token punctuation">]</span>
              <span class="token key atrule">execution_mode</span><span class="token punctuation">:</span> Thread
              <span class="token key atrule">redirect_output</span><span class="token punctuation">:</span> <span class="token string">'docker_output'</span>

        <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> <span class="token string">'docker_output'</span>
          <span class="token key atrule">title</span><span class="token punctuation">:</span> <span class="token string">'Docker Output'</span>
          <span class="token key atrule">position</span><span class="token punctuation">:</span> <span class="token punctuation">&#123;</span><span class="token key atrule">x1</span><span class="token punctuation">:</span> 60%<span class="token punctuation">,</span> <span class="token key atrule">y1</span><span class="token punctuation">:</span> 10%<span class="token punctuation">,</span> <span class="token key atrule">x2</span><span class="token punctuation">:</span> 100%<span class="token punctuation">,</span> <span class="token key atrule">y2</span><span class="token punctuation">:</span> 100%<span class="token punctuation">&#125;</span>
          <span class="token key atrule">border_color</span><span class="token punctuation">:</span> <span class="token string">'bright_white'</span>
          <span class="token key atrule">content</span><span class="token punctuation">:</span> <span class="token string">'Command output will appear here'</span>
          <span class="token key atrule">auto_scroll_bottom</span><span class="token punctuation">:</span> <span class="token boolean important">true</span></code>`),a(c);var l=n(c,10),h=s(l);t(h,()=>`<code class="language-yaml"><span class="token comment"># data_dashboard.yaml</span>
<span class="token key atrule">app</span><span class="token punctuation">:</span>
  <span class="token key atrule">layouts</span><span class="token punctuation">:</span>
    <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> <span class="token string">'main'</span>
      <span class="token key atrule">root</span><span class="token punctuation">:</span> <span class="token boolean important">true</span>
      <span class="token key atrule">title</span><span class="token punctuation">:</span> <span class="token string">'Data Visualization'</span>
      <span class="token key atrule">children</span><span class="token punctuation">:</span>
        <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> <span class="token string">'cpu_chart'</span>
          <span class="token key atrule">title</span><span class="token punctuation">:</span> <span class="token string">'CPU Usage Over Time (%)'</span>
          <span class="token key atrule">position</span><span class="token punctuation">:</span> <span class="token punctuation">&#123;</span><span class="token key atrule">x1</span><span class="token punctuation">:</span> 0%<span class="token punctuation">,</span> <span class="token key atrule">y1</span><span class="token punctuation">:</span> 0%<span class="token punctuation">,</span> <span class="token key atrule">x2</span><span class="token punctuation">:</span> 50%<span class="token punctuation">,</span> <span class="token key atrule">y2</span><span class="token punctuation">:</span> 45%<span class="token punctuation">&#125;</span>
          <span class="token key atrule">border_color</span><span class="token punctuation">:</span> <span class="token string">'bright_green'</span>
          <span class="token key atrule">chart_type</span><span class="token punctuation">:</span> line
          <span class="token key atrule">chart_data</span><span class="token punctuation">:</span> <span class="token punctuation">|</span><span class="token scalar string">
            10s,45
            20s,52
            30s,48
            40s,65
            50s,71
            60s,58
            70s,62
            80s,69</span>

        <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> <span class="token string">'memory_chart'</span>
          <span class="token key atrule">title</span><span class="token punctuation">:</span> <span class="token string">'Memory by Application (GB)'</span>
          <span class="token key atrule">position</span><span class="token punctuation">:</span> <span class="token punctuation">&#123;</span><span class="token key atrule">x1</span><span class="token punctuation">:</span> 50%<span class="token punctuation">,</span> <span class="token key atrule">y1</span><span class="token punctuation">:</span> 0%<span class="token punctuation">,</span> <span class="token key atrule">x2</span><span class="token punctuation">:</span> 100%<span class="token punctuation">,</span> <span class="token key atrule">y2</span><span class="token punctuation">:</span> 45%<span class="token punctuation">&#125;</span>
          <span class="token key atrule">border_color</span><span class="token punctuation">:</span> <span class="token string">'bright_blue'</span>
          <span class="token key atrule">chart_type</span><span class="token punctuation">:</span> bar
          <span class="token key atrule">chart_data</span><span class="token punctuation">:</span> <span class="token punctuation">|</span><span class="token scalar string">
            App1,2.1
            App2,3.4
            App3,2.8
            App4,4.1
            App5,3.2</span>

        <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> <span class="token string">'process_table'</span>
          <span class="token key atrule">title</span><span class="token punctuation">:</span> <span class="token string">'Processes'</span>
          <span class="token key atrule">position</span><span class="token punctuation">:</span> <span class="token punctuation">&#123;</span><span class="token key atrule">x1</span><span class="token punctuation">:</span> 0%<span class="token punctuation">,</span> <span class="token key atrule">y1</span><span class="token punctuation">:</span> 45%<span class="token punctuation">,</span> <span class="token key atrule">x2</span><span class="token punctuation">:</span> 60%<span class="token punctuation">,</span> <span class="token key atrule">y2</span><span class="token punctuation">:</span> 100%<span class="token punctuation">&#125;</span>
          <span class="token key atrule">border_color</span><span class="token punctuation">:</span> <span class="token string">'bright_magenta'</span>
          <span class="token key atrule">table_data</span><span class="token punctuation">:</span> <span class="token punctuation">|</span><span class="token scalar string">
            Process,PID,CPU,Memory,Status
            nginx,1234,2.3,45MB,Running
            postgres,5678,15.7,256MB,Running
            redis,9012,0.8,12MB,Running
            node,3456,8.4,128MB,Running
            docker,7890,3.2,89MB,Running</span>
          <span class="token key atrule">table_config</span><span class="token punctuation">:</span>
            <span class="token key atrule">sort_column</span><span class="token punctuation">:</span> <span class="token string">'CPU'</span>
            <span class="token key atrule">sort_ascending</span><span class="token punctuation">:</span> <span class="token boolean important">false</span>
            <span class="token key atrule">zebra_striping</span><span class="token punctuation">:</span> <span class="token boolean important">true</span>
            <span class="token key atrule">border_style</span><span class="token punctuation">:</span> rounded

        <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> <span class="token string">'disk_chart'</span>
          <span class="token key atrule">title</span><span class="token punctuation">:</span> <span class="token string">'Disk Use by Mount (%)'</span>
          <span class="token key atrule">position</span><span class="token punctuation">:</span> <span class="token punctuation">&#123;</span><span class="token key atrule">x1</span><span class="token punctuation">:</span> 60%<span class="token punctuation">,</span> <span class="token key atrule">y1</span><span class="token punctuation">:</span> 45%<span class="token punctuation">,</span> <span class="token key atrule">x2</span><span class="token punctuation">:</span> 100%<span class="token punctuation">,</span> <span class="token key atrule">y2</span><span class="token punctuation">:</span> 100%<span class="token punctuation">&#125;</span>
          <span class="token key atrule">border_color</span><span class="token punctuation">:</span> <span class="token string">'bright_yellow'</span>
          <span class="token key atrule">chart_type</span><span class="token punctuation">:</span> bar
          <span class="token key atrule">refresh_interval</span><span class="token punctuation">:</span> <span class="token number">30000</span>
          <span class="token key atrule">script</span><span class="token punctuation">:</span>
            <span class="token punctuation">-</span> df <span class="token punctuation">-</span>P <span class="token punctuation">|</span> awk 'NR<span class="token punctuation">></span>1 <span class="token important">&amp;&amp;</span> $1 ~ /^/dev// <span class="token punctuation">&#123;</span>gsub("%"<span class="token punctuation">,</span> <span class="token string">""</span><span class="token punctuation">,</span> $5); print $6 "<span class="token punctuation">,</span>" $5<span class="token punctuation">&#125;</span>'</code>`),a(l);var k=n(l,10),_=s(k);t(_,()=>`<code class="language-yaml"><span class="token comment"># devops_control.yaml</span>
<span class="token key atrule">app</span><span class="token punctuation">:</span>
  <span class="token key atrule">variables</span><span class="token punctuation">:</span>
    <span class="token key atrule">KUBE_CONTEXT</span><span class="token punctuation">:</span> <span class="token string">"prod-cluster"</span>
  <span class="token key atrule">on_keypress</span><span class="token punctuation">:</span>
    <span class="token key atrule">F2</span><span class="token punctuation">:</span> <span class="token punctuation">[</span><span class="token string">'boxmux switch_active_layout cluster'</span><span class="token punctuation">]</span>
    <span class="token key atrule">F3</span><span class="token punctuation">:</span> <span class="token punctuation">[</span><span class="token string">'boxmux switch_active_layout deploy'</span><span class="token punctuation">]</span>
  <span class="token key atrule">layouts</span><span class="token punctuation">:</span>
    <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> <span class="token string">'cluster'</span>
      <span class="token key atrule">root</span><span class="token punctuation">:</span> <span class="token boolean important">true</span>
      <span class="token key atrule">title</span><span class="token punctuation">:</span> <span class="token string">'Cluster - $&#123;KUBE_CONTEXT&#125; (F3: deployments)'</span>
      <span class="token key atrule">children</span><span class="token punctuation">:</span>
        <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> <span class="token string">'kubernetes_menu'</span>
          <span class="token key atrule">title</span><span class="token punctuation">:</span> <span class="token string">'Kubernetes'</span>
          <span class="token key atrule">position</span><span class="token punctuation">:</span> <span class="token punctuation">&#123;</span><span class="token key atrule">x1</span><span class="token punctuation">:</span> 0%<span class="token punctuation">,</span> <span class="token key atrule">y1</span><span class="token punctuation">:</span> 0%<span class="token punctuation">,</span> <span class="token key atrule">x2</span><span class="token punctuation">:</span> 25%<span class="token punctuation">,</span> <span class="token key atrule">y2</span><span class="token punctuation">:</span> 100%<span class="token punctuation">&#125;</span>
          <span class="token key atrule">border_color</span><span class="token punctuation">:</span> <span class="token string">'bright_blue'</span>
          <span class="token key atrule">tab_order</span><span class="token punctuation">:</span> <span class="token number">1</span>
          <span class="token key atrule">choices</span><span class="token punctuation">:</span>
            <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> <span class="token string">'pods'</span>
              <span class="token key atrule">content</span><span class="token punctuation">:</span> <span class="token string">'Pods'</span>
              <span class="token key atrule">script</span><span class="token punctuation">:</span> <span class="token punctuation">[</span><span class="token string">'kubectl --context=$&#123;KUBE_CONTEXT&#125; get pods -A'</span><span class="token punctuation">]</span>
              <span class="token key atrule">redirect_output</span><span class="token punctuation">:</span> <span class="token string">'cluster_output'</span>
            <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> <span class="token string">'services'</span>
              <span class="token key atrule">content</span><span class="token punctuation">:</span> <span class="token string">'Services'</span>
              <span class="token key atrule">script</span><span class="token punctuation">:</span> <span class="token punctuation">[</span><span class="token string">'kubectl --context=$&#123;KUBE_CONTEXT&#125; get svc -A'</span><span class="token punctuation">]</span>
              <span class="token key atrule">redirect_output</span><span class="token punctuation">:</span> <span class="token string">'cluster_output'</span>
            <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> <span class="token string">'top_nodes'</span>
              <span class="token key atrule">content</span><span class="token punctuation">:</span> <span class="token string">'Top Nodes'</span>
              <span class="token key atrule">script</span><span class="token punctuation">:</span> <span class="token punctuation">[</span><span class="token string">'kubectl --context=$&#123;KUBE_CONTEXT&#125; top nodes'</span><span class="token punctuation">]</span>
              <span class="token key atrule">redirect_output</span><span class="token punctuation">:</span> <span class="token string">'cluster_output'</span>
            <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> <span class="token string">'events'</span>
              <span class="token key atrule">content</span><span class="token punctuation">:</span> <span class="token string">'Events'</span>
              <span class="token key atrule">script</span><span class="token punctuation">:</span> <span class="token punctuation">[</span><span class="token string">"kubectl --context=$&#123;KUBE_CONTEXT&#125; get events -A --sort-by='.lastTimestamp'"</span><span class="token punctuation">]</span>
              <span class="token key atrule">redirect_output</span><span class="token punctuation">:</span> <span class="token string">'cluster_output'</span>

        <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> <span class="token string">'cluster_output'</span>
          <span class="token key atrule">title</span><span class="token punctuation">:</span> <span class="token string">'Command Output'</span>
          <span class="token key atrule">position</span><span class="token punctuation">:</span> <span class="token punctuation">&#123;</span><span class="token key atrule">x1</span><span class="token punctuation">:</span> 25%<span class="token punctuation">,</span> <span class="token key atrule">y1</span><span class="token punctuation">:</span> 0%<span class="token punctuation">,</span> <span class="token key atrule">x2</span><span class="token punctuation">:</span> 70%<span class="token punctuation">,</span> <span class="token key atrule">y2</span><span class="token punctuation">:</span> 100%<span class="token punctuation">&#125;</span>
          <span class="token key atrule">content</span><span class="token punctuation">:</span> <span class="token string">'Select a command'</span>

        <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> <span class="token string">'monitoring'</span>
          <span class="token key atrule">title</span><span class="token punctuation">:</span> <span class="token string">'Live Monitoring'</span>
          <span class="token key atrule">position</span><span class="token punctuation">:</span> <span class="token punctuation">&#123;</span><span class="token key atrule">x1</span><span class="token punctuation">:</span> 70%<span class="token punctuation">,</span> <span class="token key atrule">y1</span><span class="token punctuation">:</span> 0%<span class="token punctuation">,</span> <span class="token key atrule">x2</span><span class="token punctuation">:</span> 100%<span class="token punctuation">,</span> <span class="token key atrule">y2</span><span class="token punctuation">:</span> 100%<span class="token punctuation">&#125;</span>
          <span class="token key atrule">border_color</span><span class="token punctuation">:</span> <span class="token string">'bright_red'</span>
          <span class="token key atrule">refresh_interval</span><span class="token punctuation">:</span> <span class="token number">10000</span>
          <span class="token key atrule">script</span><span class="token punctuation">:</span>
            <span class="token punctuation">-</span> echo "=== Cluster ==="
            <span class="token punctuation">-</span> kubectl <span class="token punctuation">-</span><span class="token punctuation">-</span>context=$<span class="token punctuation">&#123;</span>KUBE_CONTEXT<span class="token punctuation">&#125;</span> cluster<span class="token punctuation">-</span>info 2<span class="token punctuation">></span><span class="token important">&amp;1</span> <span class="token punctuation">|</span> head <span class="token punctuation">-</span>n 3
            <span class="token punctuation">-</span> echo ""
            <span class="token punctuation">-</span> echo "=== Nodes ==="
            <span class="token punctuation">-</span> kubectl <span class="token punctuation">-</span><span class="token punctuation">-</span>context=$<span class="token punctuation">&#123;</span>KUBE_CONTEXT<span class="token punctuation">&#125;</span> top nodes 2<span class="token punctuation">></span><span class="token important">&amp;1</span> <span class="token punctuation">|</span> head <span class="token punctuation">-</span>n 5

    <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> <span class="token string">'deploy'</span>
      <span class="token key atrule">title</span><span class="token punctuation">:</span> <span class="token string">'Deployments - $&#123;KUBE_CONTEXT&#125; (F2: cluster)'</span>
      <span class="token key atrule">children</span><span class="token punctuation">:</span>
        <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> <span class="token string">'deployment_menu'</span>
          <span class="token key atrule">title</span><span class="token punctuation">:</span> <span class="token string">'Deployments'</span>
          <span class="token key atrule">position</span><span class="token punctuation">:</span> <span class="token punctuation">&#123;</span><span class="token key atrule">x1</span><span class="token punctuation">:</span> 0%<span class="token punctuation">,</span> <span class="token key atrule">y1</span><span class="token punctuation">:</span> 0%<span class="token punctuation">,</span> <span class="token key atrule">x2</span><span class="token punctuation">:</span> 25%<span class="token punctuation">,</span> <span class="token key atrule">y2</span><span class="token punctuation">:</span> 100%<span class="token punctuation">&#125;</span>
          <span class="token key atrule">border_color</span><span class="token punctuation">:</span> <span class="token string">'bright_green'</span>
          <span class="token key atrule">tab_order</span><span class="token punctuation">:</span> <span class="token number">1</span>
          <span class="token key atrule">choices</span><span class="token punctuation">:</span>
            <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> <span class="token string">'restart'</span>
              <span class="token key atrule">content</span><span class="token punctuation">:</span> <span class="token string">'Rolling Restart'</span>
              <span class="token key atrule">script</span><span class="token punctuation">:</span> <span class="token punctuation">[</span><span class="token string">'kubectl --context=$&#123;KUBE_CONTEXT&#125; rollout restart deployment/app 2>&amp;1'</span><span class="token punctuation">]</span>
              <span class="token key atrule">redirect_output</span><span class="token punctuation">:</span> <span class="token string">'deployment_log'</span>
            <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> <span class="token string">'rollout_status'</span>
              <span class="token key atrule">content</span><span class="token punctuation">:</span> <span class="token string">'Rollout Status'</span>
              <span class="token key atrule">script</span><span class="token punctuation">:</span> <span class="token punctuation">[</span><span class="token string">'kubectl --context=$&#123;KUBE_CONTEXT&#125; rollout status deployment/app 2>&amp;1'</span><span class="token punctuation">]</span>
              <span class="token key atrule">execution_mode</span><span class="token punctuation">:</span> Thread
              <span class="token key atrule">redirect_output</span><span class="token punctuation">:</span> <span class="token string">'deployment_log'</span>
            <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> <span class="token string">'rollback'</span>
              <span class="token key atrule">content</span><span class="token punctuation">:</span> <span class="token string">'Roll Back'</span>
              <span class="token key atrule">script</span><span class="token punctuation">:</span> <span class="token punctuation">[</span><span class="token string">'kubectl --context=$&#123;KUBE_CONTEXT&#125; rollout undo deployment/app 2>&amp;1'</span><span class="token punctuation">]</span>
              <span class="token key atrule">redirect_output</span><span class="token punctuation">:</span> <span class="token string">'deployment_log'</span>

        <span class="token punctuation">-</span> <span class="token key atrule">id</span><span class="token punctuation">:</span> <span class="token string">'deployment_log'</span>
          <span class="token key atrule">title</span><span class="token punctuation">:</span> <span class="token string">'Deployment Log'</span>
          <span class="token key atrule">position</span><span class="token punctuation">:</span> <span class="token punctuation">&#123;</span><span class="token key atrule">x1</span><span class="token punctuation">:</span> 25%<span class="token punctuation">,</span> <span class="token key atrule">y1</span><span class="token punctuation">:</span> 0%<span class="token punctuation">,</span> <span class="token key atrule">x2</span><span class="token punctuation">:</span> 100%<span class="token punctuation">,</span> <span class="token key atrule">y2</span><span class="token punctuation">:</span> 100%<span class="token punctuation">&#125;</span>
          <span class="token key atrule">border_color</span><span class="token punctuation">:</span> <span class="token string">'bright_yellow'</span>
          <span class="token key atrule">content</span><span class="token punctuation">:</span> <span class="token string">'Deployment output will appear here'</span>
          <span class="token key atrule">auto_scroll_bottom</span><span class="token punctuation">:</span> <span class="token boolean important">true</span></code>`),a(k),v(10),f(r,u)}const O=Object.freeze(Object.defineProperty({__proto__:null,default:T,metadata:i},Symbol.toStringTag,{value:"Module"}));export{O as _};
