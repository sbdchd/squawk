merge into t using u on true when matched then insert values (1);

merge into t using u on true when not matched then update set a = 1;

merge into t using on true when matched then delete;

merge into t using u on t.id = u.id when not matched then insert (a, b, c) overriding user value default values;
