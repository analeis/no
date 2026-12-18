# Parity contract

Rule IDs keep the names used by the reference project. Fixtures,
documentation and the support matrix stay easy to map.

For each fixture (shell, platform, script, output, environment):

1. The first suggestion must be identical to the reference.
2. The remaining suggestions must equal the reference set. Order may differ
   where the reference order comes from its priority arithmetic.
3. Rules that depend on machine state are tested with mocked probes.

Documented divergences live in a single list, each with a reason. The list
starts small and grows only through review:

* The reference ships `test.py.py` as a rule file. We expose the same behavior
  under the name `pytest_command`.
