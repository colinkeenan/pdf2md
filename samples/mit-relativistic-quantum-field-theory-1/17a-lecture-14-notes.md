<!-- pdf2md:added -->
[← Lecture 13 Notes](16a-lecture-13-notes.md) · [Contents](00-contents.md) · [Lecture 14: transcript](17-lecture-14-lorentz-covariance-of-the-dirac-equation.md) · [Lecture 15 Notes →](18a-lecture-15-notes.md)

---

# Lecture 14 Notes

<sup>Lecture 14 · 8.323 Relativistic Quantum Field Theory I, Spring 2023</sup>

> [!NOTE]
> **Written by Claude** from the recording of the lecture; these are not notes by the course staff. The equations are read from the blackboard in the [video](https://www.youtube.com/watch?v=YgyshX9T3S4), the text between them is rewritten from the [transcript](17-lecture-14-lorentz-covariance-of-the-dirac-equation.md). A time such as ▶ 5:45 opens the video at that place. Where something is added to the lecture or differs from the board, a note like this one says so.

## <a id="s-lecture-14-mar-22-2023"></a>Lecture 14 (Mar. 22, 2023)

_Lorentz covariance of the Dirac equation: how a spinor transforms under a Lorentz transformation, the Lorentz generators in the spinor representation and their properties, the Dirac adjoint, the Dirac action, and the first steps towards the classical solutions of the Dirac equation._

<a id="s-14-1"></a>

## 14.1 Recap: The Dirac Equation

<sup>[▶ 0:10](https://www.youtube.com/watch?v=YgyshX9T3S4&t=10s)</sup>

Last time we introduced the Dirac equation,

<a id="eq-14.1"></a>

```math
( \gamma^{\mu} \partial_{\mu} - m ) \, \psi ( x ) = 0 . \qquad \text{(14.1)}
```

Two spaces are intertwined here, and one has to be careful to keep them apart. One is the ordinary physical spacetime, with coordinates $`x^{\mu}`$; $`\psi`$ is a function on it. The other is an internal space, labeled by the indices of $`\psi`$ and of $`\gamma^{\mu}`$ that are suppressed in [(14.1)](#eq-14.1): $`\psi`$ has four components $`\psi_{\alpha}`$, $`\alpha = 1 , 2 , 3 , 4`$, and each $`\gamma^{\mu}`$ is a $`4 \times 4`$ matrix $`( \gamma^{\mu} )_{\alpha}{}^{\beta}`$. The space labeled by $`\alpha`$ is called the **spinor space**. So [(14.1)](#eq-14.1) is a matrix equation: altogether four equations, one for each component.

The $`\gamma^{\mu}`$ are not ordinary matrices. They satisfy

<a id="eq-14.2"></a>

```math
\{ \gamma^{\mu} , \gamma^{\nu} \} = 2 \eta^{\mu \nu} . \qquad \text{(14.2)}
```

Gamma matrices with different indices anticommute, since for $`\mu \neq \nu`$ the right-hand side is zero: passing one through the other gives a minus sign. Their squares are $`( \gamma^{0} )^{2} = - 1`$, because $`\eta^{00} = - 1`$, and $`( \gamma^{i} )^{2} = 1`$.

Not all the $`\gamma^{\mu}`$ are Hermitian. The relation is

<a id="eq-14.3"></a>

```math
( \gamma^{\mu} )^{\dagger} = \gamma^{0} \gamma^{\mu} \gamma^{0} . \qquad \text{(14.3)}
```

For $`\mu = 0`$ the right-hand side is $`\gamma^{0} ( \gamma^{0} )^{2} = - \gamma^{0}`$: $`\gamma^{0}`$ is anti-Hermitian. For $`\mu = i`$ we pass one $`\gamma^{0}`$ through $`\gamma^{i}`$, which gives a minus sign, and $`( \gamma^{0} )^{2}`$ gives another, so $`( \gamma^{i} )^{\dagger} = \gamma^{i}`$: the $`\gamma^{i}`$ are Hermitian.

We also said last time that there are many choices for the $`\gamma^{\mu}`$, all physically equivalent. Different choices are convenient for different purposes; which one makes a given problem easier to manipulate comes with a little experience.

From the questions:

- "$`( \gamma^{i} )^{2} = 1`$" means the identity matrix, and "$`( \gamma^{0} )^{2} = - 1`$" means minus the identity matrix.
- In the convention of this course there is no $`i`$ in front of the derivative in [(14.1)](#eq-14.1). The metric $`\eta^{\mu \nu}`$ in [(14.2)](#eq-14.2) is the mostly-plus one. People who use the mostly-minus metric may have an $`i`$ there; it depends on the convention chosen in defining the gamma matrices. Different conventions are annoying, but sticking to one of them is fine.
- [(14.3)](#eq-14.3) is nothing more than a compact way of writing that $`\gamma^{0}`$ is anti-Hermitian and the $`\gamma^{i}`$ are Hermitian. It is useful because all the $`\gamma^{\mu}`$ can then be treated in the same way, without always separating them.

<a id="s-14-2"></a>

## 14.2 Lorentz Covariance

<sup>[▶ 6:05](https://www.youtube.com/watch?v=YgyshX9T3S4&t=365s)</sup>

We now discuss the Lorentz covariance of the Dirac equation, which we began last time. Lorentz covariance means that the equation looks the same in all Lorentz frames. We start in a frame with coordinates $`x^{\mu}`$ and go to another frame by a Lorentz transformation,

<a id="eq-14.4"></a>

```math
x^{\mu} \to x^{\prime \mu} = \Lambda^{\mu}{}_{\nu} \, x^{\nu} . \qquad \text{(14.4)}
```

The equation is Lorentz covariant if, written in the new frame in terms of $`x^{\prime \mu}`$, it has the same form.

At the end of the last lecture we discussed the equation of a scalar field. For a scalar, the field in the new frame, evaluated at the new coordinate, equals the old field at the old coordinate:

<a id="eq-14.5"></a>

```math
\phi' ( x' ) = \phi ( x ) . \qquad \text{(14.5)}
```

Another equation we have seen is the Maxwell equation, for the vector potential $`A_{\mu} ( x )`$. Here we have to think about how $`A_{\mu}`$ transforms. $`A_{\mu}`$ is a four-vector in spacetime, so it should also transform as a vector:

<a id="eq-14.6"></a>

```math
A_{\mu}' ( x' ) = \Lambda_{\mu}{}^{\nu} A_{\nu} ( x ) . \qquad \text{(14.6)}
```

In contrast to the scalar, $`A_{\mu}'`$ at the new position is a linear superposition of the values of the components at the original position, and this superposition is itself the Lorentz transformation, because $`A_{\mu}`$ is a vector: under a Lorentz transformation the components of $`A_{\mu}`$ are also mixed with each other. Given [(14.6)](#eq-14.6), you should convince yourself (it takes a couple of minutes) that

<a id="eq-14.7"></a>

```math
\partial_{\mu} F^{\mu \nu} = 0 \quad \Longleftrightarrow \quad \partial_{\mu}' F^{\prime \mu \nu} = 0 , \qquad \text{(14.7)}
```

where $`F^{\prime \mu \nu}`$ is built from the new $`A_{\mu}'`$. The two equations are equivalent: the equation has exactly the same form in the new frame.

<a id="s-14-3"></a>

## 14.3 How a Spinor Transforms

<sup>[▶ 10:20](https://www.youtube.com/watch?v=YgyshX9T3S4&t=620s)</sup>

For the Dirac equation we again need to ask how $`\psi`$ transforms under a Lorentz transformation. But $`\psi`$ is a completely new object. In the Maxwell case we know that $`A_{\mu}`$ is a spacetime vector, so we can easily guess how it should transform. The spinor space is completely new, and we have to figure out the transformation.

Suppose that under a Lorentz transformation $`\Lambda`$,

<a id="eq-14.8"></a>

```math
\psi_{\alpha}' ( x' ) = S_{\alpha}{}^{\beta} \, \psi_{\beta} ( x ) \qquad \text{(14.8)}
```

for some matrix $`S ( \Lambda )`$. Since $`\psi`$ carries an index, its value at the new position can in principle be given by the value at the old position with the components mixed, that is, rotated in the internal space, just as for the Maxwell field in [(14.6)](#eq-14.6).

Lorentz covariance is then the statement that, starting from [(14.1)](#eq-14.1), we should find in the new frame

<a id="eq-14.9"></a>

```math
( \gamma^{\mu} \partial_{\mu}' - m ) \, \psi' ( x' ) = 0 , \qquad \text{(14.9)}
```

an identical equation with everything primed. We emphasize that **$`\gamma^{\mu}`$ does not change**, although it carries an index $`\mu`$. The $`\gamma^{\mu}`$ are just four constant matrices. They are not dynamical variables and do not transform under any spacetime transformation.

So the question of the Lorentz covariance of the Dirac equation boils down to this: **can we find such an $`S`$?** If we can find an $`S`$ for which [(14.1)](#eq-14.1) implies [(14.9)](#eq-14.9), then the Dirac equation is Lorentz covariant, and [(14.8)](#eq-14.8) is how $`\psi`$ should transform. The field $`\psi`$ is called the **Dirac field**, or the spinor field, or the Dirac spinor field.

From the questions:

- For a scalar field we earlier wrote transformations either as a change of the field, $`\phi \to \phi'`$, or as a change of the coordinates. If one talks about the transformation of the field itself, it is just that the function changes. Here we ask about the form of the equation in the new frame. In the new frame the form of the function changes and the coordinate changes as well, so for covariance the new function has to be evaluated at the new position. That is what it means for things to look the same in different frames.
- In mathematical language, $`S`$ is the representation of $`\Lambda`$ in the spinor space: a representation of the Lorentz group. We come back to this language later.

<a id="s-14-4"></a>

## 14.4 The Condition on $`S`$

<sup>[▶ 16:10](https://www.youtube.com/watch?v=YgyshX9T3S4&t=970s)</sup>

Before looking for $`S`$ we write out $`\partial_{\mu}'`$, the derivative with respect to the new coordinate. By the chain rule,

<a id="eq-14.10"></a>

```math
\partial_{\mu}' = \frac{\partial}{\partial x^{\prime \mu}} = \frac{\partial}{\partial x^{\nu}} \, ( \Lambda^{- 1} )^{\nu}{}_{\mu} . \qquad \text{(14.10)}
```

This is easy to see: $`\partial_{\mu}`$ contracted with $`x^{\mu}`$ has to be a singlet, so $`\partial_{\mu}`$ transforms with the inverse matrix. It follows that

<a id="eq-14.11"></a>

```math
\gamma^{\mu} \partial_{\mu}' = ( \Lambda^{- 1} )^{\nu}{}_{\mu} \, \gamma^{\mu} \partial_{\nu} . \qquad \text{(14.11)}
```

With this preparation we try to obtain [(14.9)](#eq-14.9) from [(14.1)](#eq-14.1). Multiply [(14.1)](#eq-14.1) from the left by the matrix $`S`$ (as always, the spinor indices are suppressed and everything is written in matrix form):

<a id="eq-14.12"></a>

```math
S \, ( \gamma^{\mu} \partial_{\mu} - m ) \, \psi = 0 . \qquad \text{(14.12)}
```

$`S`$ acts in the same space as $`\gamma^{\mu}`$, and in general the two do not commute. But $`m`$ is a constant, so $`S`$ can be passed through it; in the first term we insert $`S^{- 1} S`$:

<a id="eq-14.13"></a>

```math
( S \gamma^{\mu} S^{- 1} \partial_{\mu} - m ) \, S \psi = 0 . \qquad \text{(14.13)}
```

By [(14.8)](#eq-14.8), $`S \psi`$ is $`\psi' ( x' )`$, so

<a id="eq-14.14"></a>

```math
( S \gamma^{\mu} S^{- 1} \partial_{\mu} - m ) \, \psi' ( x' ) = 0 . \qquad \text{(14.14)}
```

Now compare with [(14.9)](#eq-14.9), in which $`\gamma^{\mu} \partial_{\mu}'`$ is given by [(14.11)](#eq-14.11). Matching $`\partial_{\nu}`$ with $`\partial_{\nu}`$ (the indices $`\mu`$ and $`\nu`$ have to be exchanged in one of the two expressions), we conclude that [(14.1)](#eq-14.1) implies [(14.9)](#eq-14.9) if

<a id="eq-14.15"></a>

```math
S \gamma^{\mu} S^{- 1} = ( \Lambda^{- 1} )^{\mu}{}_{\nu} \, \gamma^{\nu} . \qquad \text{(14.15)}
```

This is the equation that has to be satisfied. We must find a matrix $`S`$ which, acting on the set of matrices $`\gamma^{\mu}`$ in this way, gives the right-hand side: as if $`\gamma^{\mu}`$ itself were transformed by the inverse Lorentz transformation.

From the questions:

- $`S`$ can be passed through $`\partial_{\mu}`$ because $`x^{\mu}`$ and $`\psi_{\alpha}`$ live in different spaces. $`S`$ and $`\gamma^{\mu}`$ are constants: they do not depend on the location in spacetime, and $`\partial_{\mu}`$ does not act on them. $`S`$ only rotates the components of $`\psi`$ among each other at a single point.
- [(14.15)](#eq-14.15) does not say that $`\gamma^{\mu}`$ is transformed in place of, or in addition to, $`\partial_{\mu}`$. We want to obtain [(14.9)](#eq-14.9) from [(14.1)](#eq-14.1), and each of the two equations is taken one step: from [(14.1)](#eq-14.1) we reach [(14.14)](#eq-14.14), and in [(14.9)](#eq-14.9) we insert the transformation [(14.11)](#eq-14.11) of the derivative. Then the two are matched, and [(14.15)](#eq-14.15) is the condition for them to agree.

<a id="s-14-5"></a>

## 14.5 Finding $`S`$

<sup>[▶ 22:50](https://www.youtube.com/watch?v=YgyshX9T3S4&t=1370s)</sup>

**14.5.1 Infinitesimal Transformations**

To find $`S`$ we use a trick that we have used before: we consider infinitesimal transformations. Once one knows how to do the infinitesimal transformations, one always knows how to do the finite ones, and the infinitesimal ones are much easier.

Consider $`\Lambda^{\mu}{}_{\nu}`$ close to the identity,

<a id="eq-14.16"></a>

```math
\Lambda^{\mu}{}_{\nu} = \delta^{\mu}{}_{\nu} + \omega^{\mu}{}_{\nu} , \qquad \omega_{\mu \nu} = - \omega_{\nu \mu} , \qquad \text{(14.16)}
```

with $`\omega`$ infinitesimal; recall from our earlier discussion that $`\omega_{\mu \nu}`$, with the index lowered, is antisymmetric. We work everything out to first order in $`\omega`$. To this order the inverse matrix is

<a id="eq-14.17"></a>

```math
( \Lambda^{- 1} )^{\mu}{}_{\nu} = \delta^{\mu}{}_{\nu} - \omega^{\mu}{}_{\nu} . \qquad \text{(14.17)}
```

When $`\Lambda`$ is close to the identity, the right-hand side of [(14.15)](#eq-14.15) is $`\gamma^{\mu}`$ plus something proportional to $`\omega`$. Then $`S`$ must have the same structure: the identity plus something linear in $`\omega_{\mu \nu}`$. By convention we write

<a id="eq-14.18"></a>

```math
S = 1 - \frac{i}{2} \, \omega_{\mu \nu} \Sigma^{\mu \nu} , \qquad S^{- 1} = 1 + \frac{i}{2} \, \omega_{\mu \nu} \Sigma^{\mu \nu} . \qquad \text{(14.18)}
```

$`S`$ is a $`4 \times 4`$ matrix and the $`\omega_{\mu \nu}`$ are just numbers, so the $`\Sigma^{\mu \nu}`$ are a set of $`4 \times 4`$ matrices in the spinor space, $`\Sigma^{\mu \nu} = ( \Sigma^{\mu \nu} )^{\alpha}{}_{\beta}`$: each $`\omega_{\mu \nu}`$ can in principle multiply an independent matrix. This is the most general expansion to linear order in $`\omega`$; $`\Sigma^{\mu \nu}`$ is essentially the first derivative of $`S`$ with respect to $`\omega_{\mu \nu}`$. The factor $`i / 2`$ is a convention, and the inverse is obtained, to leading order, by changing the sign.

Now insert $`S`$ and $`S^{- 1}`$ into [(14.15)](#eq-14.15), expand both sides to first order in $`\omega`$, and equate the coefficients. It is a couple of lines of algebra, which you are urged to do yourself. One finds

<a id="eq-14.19"></a>

```math
i \, [ \Sigma^{\lambda \rho} , \gamma^{\mu} ] = \eta^{\lambda \mu} \gamma^{\rho} - \eta^{\rho \mu} \gamma^{\lambda} . \qquad \text{(14.19)}
```

The left-hand side is easy to understand: as in the Baker–Hausdorff formula, to first order one always gets a commutator. On the right-hand side one essentially has $`\omega^{\mu}{}_{\nu}`$, whose index has to be lowered, which brings in the $`\eta`$'s; there are two terms because the expression must be antisymmetric in $`\lambda`$ and $`\rho`$.

It remains to solve [(14.19)](#eq-14.19). If we can find $`\Sigma^{\lambda \rho}`$ that satisfy it, we are done. One does this by trial and error, and the bottom line is that there is a solution:

<a id="eq-14.20"></a>

```math
\Sigma^{\lambda \rho} = \frac{i}{4} \, [ \gamma^{\lambda} , \gamma^{\rho} ] . \qquad \text{(14.20)}
```

The nice thing about a solution that other people have found is that one can simply check it: insert [(14.20)](#eq-14.20) into [(14.19)](#eq-14.19), and use [(14.2)](#eq-14.2) over and over. This is again left as an exercise.

> [!NOTE]
> **Note by Claude.** The two steps the lecture leaves as exercises are short. To first order, $`S \gamma^{\mu} S^{- 1} = \gamma^{\mu} - \tfrac{i}{2} \omega_{\lambda \rho} [ \Sigma^{\lambda \rho} , \gamma^{\mu} ]`$, while the right-hand side of [(14.15)](#eq-14.15) is $`\gamma^{\mu} - \omega^{\mu}{}_{\nu} \gamma^{\nu} = \gamma^{\mu} - \tfrac{1}{2} \omega_{\lambda \rho} ( \eta^{\lambda \mu} \gamma^{\rho} - \eta^{\rho \mu} \gamma^{\lambda} )`$, where the antisymmetry of $`\omega_{\lambda \rho}`$ was used; equating the coefficients of $`\omega_{\lambda \rho}`$ gives [(14.19)](#eq-14.19). For the check of [(14.20)](#eq-14.20): by [(14.2)](#eq-14.2), $`[ \gamma^{\lambda} , \gamma^{\rho} ] = 2 \gamma^{\lambda} \gamma^{\rho} - 2 \eta^{\lambda \rho}`$ and $`[ \gamma^{\lambda} \gamma^{\rho} , \gamma^{\mu} ] = \gamma^{\lambda} \{ \gamma^{\rho} , \gamma^{\mu} \} - \{ \gamma^{\lambda} , \gamma^{\mu} \} \gamma^{\rho} = 2 \eta^{\rho \mu} \gamma^{\lambda} - 2 \eta^{\lambda \mu} \gamma^{\rho}`$, so that $`i \, [ \Sigma^{\lambda \rho} , \gamma^{\mu} ] = - \tfrac{1}{2} [ \gamma^{\lambda} \gamma^{\rho} , \gamma^{\mu} ] = \eta^{\lambda \mu} \gamma^{\rho} - \eta^{\rho \mu} \gamma^{\lambda}`$.

**14.5.2 Finite Transformations**

<sup>[▶ 32:45](https://www.youtube.com/watch?v=YgyshX9T3S4&t=1965s)</sup>

Given this, we can immediately write down the finite transformation. To each finite $`\Lambda^{\mu}{}_{\nu}`$ corresponds an $`\omega_{\mu \nu}`$, which is then also finite, and $`S`$ is obtained by exponentiating:

<a id="eq-14.21"></a>

```math
S = \exp \left[ - \frac{i}{2} \, \omega_{\mu \nu} \Sigma^{\mu \nu} \right] , \qquad \text{(14.21)}
```

with $`\Sigma^{\mu \nu}`$ given by [(14.20)](#eq-14.20). You can check that this satisfies [(14.15)](#eq-14.15), now for finite transformations.

So such an $`S`$ exists: the Dirac equation is Lorentz covariant, with $`\psi`$ transforming as in [(14.8)](#eq-14.8).

<a id="s-14-6"></a>

## 14.6 Remarks on $`S`$

<sup>[▶ 34:20](https://www.youtube.com/watch?v=YgyshX9T3S4&t=2060s)</sup>

**14.6.1 Remark 1: Generators; Rotations and Boosts**

$`S`$ generates Lorentz transformations in the spinor space: it acts only on the indices $`\alpha`$, $`\beta`$. In our standard terminology, the $`\Sigma^{\mu \nu}`$ are the **generators** of the transformation.

When $`\mu`$, $`\nu`$ are both spatial directions, $`\omega_{\mu \nu}`$ corresponds to a spatial rotation, and $`\omega_{0 i}`$ corresponds to a boost. Recall from our discussion of Lorentz transformations that $`\omega_{i j}`$ is the rotation angle in the $`i j`$ plane. So

<a id="eq-14.22"></a>

```math
\Sigma^{i j} = \frac{i}{4} \, [ \gamma^{i} , \gamma^{j} ] \qquad \text{(14.22)}
```

are the **generators of rotations** (in the $`i j`$ plane). Since the $`\gamma^{i}`$ are Hermitian, $`\Sigma^{i j}`$ is Hermitian too: taking the dagger, the $`i`$ gives a minus sign and the commutator gives another,

<a id="eq-14.23"></a>

```math
( \gamma^{i} )^{\dagger} = \gamma^{i} \quad \Longrightarrow \quad ( \Sigma^{i j} )^{\dagger} = \Sigma^{i j} . \qquad \text{(14.23)}
```

This means that the $`S`$ of a rotation,

<a id="eq-14.24"></a>

```math
S = \exp \left[ - \frac{i}{2} \, \omega_{i j} \Sigma^{i j} \right] , \qquad \text{(14.24)}
```

is a **unitary** matrix.

Now consider

<a id="eq-14.25"></a>

```math
\Sigma^{0 i} = \frac{i}{4} \, [ \gamma^{0} , \gamma^{i} ] , \qquad \text{(14.25)}
```

which is of the form $`\gamma^{0} \gamma^{i}`$. These are the **generators of boosts** in the $`i`$-th direction, in the spinor space. Because $`\gamma^{0}`$ gets a minus sign under the dagger, $`\Sigma^{0 i}`$ does as well; it is anti-Hermitian:

<a id="eq-14.26"></a>

```math
( \Sigma^{0 i} )^{\dagger} = - \Sigma^{0 i} . \qquad \text{(14.26)}
```

Therefore the matrix of a boost,

<a id="eq-14.27"></a>

```math
S = \exp \left( - \frac{i}{2} \, \omega_{0 i} \Sigma^{0 i} \right) , \qquad \text{(14.27)}
```

is **not unitary**.

> [!NOTE]
> **Note by Claude.** [(14.27)](#eq-14.27) is as on the board and shows the structure of the exponent. In $`\omega_{\mu \nu} \Sigma^{\mu \nu}`$ of [(14.21)](#eq-14.21) a pure boost appears twice, as $`\omega_{0 i} \Sigma^{0 i}`$ and as the equal term $`\omega_{i 0} \Sigma^{i 0}`$, so written with $`\omega_{0 i}`$ alone the exponent of [(14.21)](#eq-14.21) is $`- i \, \omega_{0 i} \Sigma^{0 i}`$. (In [(14.24)](#eq-14.24) the sum over $`i`$ and $`j`$ already contains both orders.) Either way the exponent of a boost is a Hermitian matrix, by [(14.26)](#eq-14.26), and that of a rotation is $`- i`$ times a Hermitian matrix, by [(14.23)](#eq-14.23); this is the difference between the two cases.

**14.6.2 Remark 2: $`S`$ Is Not Unitary**

<sup>[▶ 40:10](https://www.youtube.com/watch?v=YgyshX9T3S4&t=2410s)</sup>

Normally, as we said before, a symmetry transformation is a unitary transformation. But here we have a classical transformation, and its matrix is not unitary. For a general Lorentz transformation, which includes both rotations and boosts,

<a id="eq-14.28"></a>

```math
S S^{\dagger} \neq 1 \qquad \text{(14.28)}
```

(and likewise $`S^{\dagger} S \neq 1`$). This has important consequences, for example for writing down an action for the Dirac equation. So far we have only written the equation. Previously we always started from the action and derived the equation of motion from it; in this case, since the spinor is a completely new concept, we started from the equation. An action must by definition be Lorentz invariant, so to write one we have to construct quantities that are invariant under Lorentz transformations, and for that [(14.28)](#eq-14.28) is the key.

The easiest quantity to think of is $`\psi^{\dagger} \psi`$: $`\psi^{\dagger}`$ is a row vector and $`\psi`$ is a column vector, so together they automatically give a number. But under a Lorentz transformation

<a id="eq-14.29"></a>

```math
\psi^{\dagger} \psi \to \psi^{\dagger} S^{\dagger} S \, \psi , \qquad \text{(14.29)}
```

and since $`S^{\dagger} S`$ is not equal to $`1`$, **$`\psi^{\dagger} \psi`$ is not a scalar** under Lorentz transformations. We have to search a little harder to find a scalar.

From the questions: Hermiticity is usually defined with respect to an inner product, and none has been introduced on the spinor space. But we are not talking about quantum mechanics here. These are classical equations, and $`S`$, $`\gamma^{\mu}`$ and $`\Sigma^{\mu \nu}`$ are just ordinary $`4 \times 4`$ matrices; the question is only whether they are unitary (or Hermitian) as matrices.

**14.6.3 Remark 3: $`S^{\dagger}`$**

<sup>[▶ 43:45](https://www.youtube.com/watch?v=YgyshX9T3S4&t=2625s)</sup>

We get a hint from looking at what $`S^{\dagger}`$ really is. Recall [(14.3)](#eq-14.3), $`( \gamma^{\mu} )^{\dagger} = \gamma^{0} \gamma^{\mu} \gamma^{0}`$. Since $`\Sigma^{\mu \nu}`$ is just a commutator of gamma matrices, one easily works out from it the dagger of $`\Sigma^{\mu \nu}`$ in a uniform form (above we wrote it separately for $`\Sigma^{i j}`$ and $`\Sigma^{0 i}`$):

<a id="eq-14.30"></a>

```math
( \Sigma^{\mu \nu} )^{\dagger} = - \gamma^{0} \, \Sigma^{\mu \nu} \gamma^{0} . \qquad \text{(14.30)}
```

Then

<a id="eq-14.31"></a>

```math
\begin{aligned} S^{\dagger} &= \exp \left[ \frac{i}{2} \, \omega_{\mu \nu} ( \Sigma^{\mu \nu} )^{\dagger} \right] = \exp \left[ - \frac{i}{2} \, \omega_{\mu \nu} \, \gamma^{0} \Sigma^{\mu \nu} \gamma^{0} \right] \\ &= - \gamma^{0} \exp \left[ \frac{i}{2} \, \omega_{\mu \nu} \Sigma^{\mu \nu} \right] \gamma^{0} . \end{aligned} \qquad \text{(14.31)}
```

In the second line the $`\gamma^{0}`$'s have been taken outside the exponential, which is possible because $`( \gamma^{0} )^{2} = - 1`$. Think of the Taylor expansion of the exponential: in each power, the $`\gamma^{0}`$ at the end of one factor pairs with the $`\gamma^{0}`$ at the beginning of the next and gives $`- 1`$, so only the first and the last $`\gamma^{0}`$ are left; and these factors of $`- 1`$ change the minus sign in the exponent into a plus sign. The exponential that remains is $`S^{- 1}`$. So we find the nice relation

<a id="eq-14.32"></a>

```math
S^{\dagger} = - \gamma^{0} S^{- 1} \gamma^{0} . \qquad \text{(14.32)}
```

This tells us that the quantity $`\psi^{\dagger} \gamma^{0} \psi`$ should transform as a scalar. Indeed, under a Lorentz transformation,

<a id="eq-14.33"></a>

```math
\psi^{\dagger} \gamma^{0} \psi \to \psi^{\dagger} S^{\dagger} \gamma^{0} S \, \psi = - \psi^{\dagger} \gamma^{0} S^{- 1} \gamma^{0} \gamma^{0} S \, \psi = \psi^{\dagger} \gamma^{0} \psi . \qquad \text{(14.33)}
```

The product $`\gamma^{0} \gamma^{0} = - 1`$ cancels the minus sign in front, and $`S^{- 1}`$ cancels $`S`$. So $`\psi^{\dagger} \gamma^{0} \psi`$ is Lorentz invariant.

<a id="s-14-7"></a>

## 14.7 The Dirac Adjoint $`\bar{\psi}`$

<sup>[▶ 49:05](https://www.youtube.com/watch?v=YgyshX9T3S4&t=2945s)</sup>

Since this combination is used all the time, it is convenient to introduce a new notation,

<a id="eq-14.34"></a>

```math
\bar{\psi} = \psi^{\dagger} \gamma^{0} . \qquad \text{(14.34)}
```

(All of this is classical: the dagger and everything else here is just matrix manipulation.) Then [(14.33)](#eq-14.33) says that **$`\bar{\psi} \psi`$ is a scalar**.

It is convenient to work out how $`\bar{\psi}`$ transforms by itself. As exercises, check with [(14.32)](#eq-14.32) that under a Lorentz transformation

<a id="eq-14.35"></a>

```math
\bar{\psi}' ( x' ) = \bar{\psi} ( x ) \, S^{- 1} , \qquad \text{(14.35)}
```

and that

<a id="eq-14.36"></a>

```math
\gamma^{\mu} \partial_{\mu}' \, \psi' ( x' ) = S \, \gamma^{\mu} \partial_{\mu} \psi . \qquad \text{(14.36)}
```

For [(14.36)](#eq-14.36) one does not need $`S^{\dagger}`$, only how $`\partial_{\mu}'`$ and $`\psi`$ transform ([(14.11)](#eq-14.11), [(14.15)](#eq-14.15) and [(14.8)](#eq-14.8)).

The combination $`\gamma^{\mu} \partial_{\mu}`$ will appear a lot, because it appears in the Dirac equation, so we introduce a notation for it as well:

<a id="eq-14.37"></a>

```math
\gamma^{\mu} \partial_{\mu} \equiv {\partial\!\!\!/} . \qquad \text{(14.37)}
```

In general, anything with a slash is that thing contracted with $`\gamma^{\mu}`$. Then [(14.36)](#eq-14.36) reads

<a id="eq-14.38"></a>

```math
{\partial\!\!\!/}^{\prime} \psi' ( x' ) = S \, {\partial\!\!\!/} \psi ( x ) . \qquad \text{(14.38)}
```

One more thing that you can work out yourself, once equipped with these transformations: **$`\bar{\psi} \gamma^{\mu} \psi`$ transforms as a vector**,

<a id="eq-14.39"></a>

```math
\bar{\psi}' ( x' ) \, \gamma^{\mu} \, \psi' ( x' ) = \Lambda^{\mu}{}_{\nu} \left( \bar{\psi} ( x ) \, \gamma^{\nu} \, \psi ( x ) \right) . \qquad \text{(14.39)}
```

Viewing the whole combination as a vector, the primed quantity equals the Lorentz transformation $`\Lambda`$ acting on the unprimed one. This again follows just from the transformation $`S`$ and the relations between the gamma matrices.

<a id="s-14-8"></a>

## 14.8 The Dirac Action

<sup>[▶ 54:50](https://www.youtube.com/watch?v=YgyshX9T3S4&t=3290s)</sup>

With these preparations we can write down the action that gives rise to the Dirac equation. We just write down the answer, which is very intuitive:

<a id="eq-14.40"></a>

```math
S = - i \int d^{4} x \; \bar{\psi} \, ( \gamma^{\mu} \partial_{\mu} - m ) \, \psi . \qquad \text{(14.40)}
```

(Here $`S`$ is the action, not the matrix $`S ( \Lambda )`$.) There are several things to unpack.

**It is a Lorentz scalar.** The action involves only two quantities: $`\bar{\psi} \psi`$ in the mass term, which is a scalar, and $`\bar{\psi} \gamma^{\mu} \partial_{\mu} \psi`$, for which [(14.35)](#eq-14.35) and [(14.38)](#eq-14.38) give $`\bar{\psi}' {\partial\!\!\!/}^{\prime} \psi' = \bar{\psi} S^{- 1} S \, {\partial\!\!\!/} \psi = \bar{\psi} \, {\partial\!\!\!/} \psi`$. So the action is Lorentz invariant.

**The factor $`i`$ makes the action real.** Taking the complex conjugate of the integrand without the $`i`$ gives a minus sign, so the $`i`$ is needed. You can check, going through the relations above (it is two lines), that

<a id="eq-14.41"></a>

```math
( \bar{\psi} \psi )^{\dagger} = - \bar{\psi} \psi , \qquad \text{(14.41)}
```

and, with slightly more work, that the other term is equal to minus itself up to total derivatives:

<a id="eq-14.42"></a>

```math
( \bar{\psi} \gamma^{\mu} \partial_{\mu} \psi )^{\dagger} = - \bar{\psi} \gamma^{\mu} \partial_{\mu} \psi + \text{total derivatives} . \qquad \text{(14.42)}
```

The total derivatives give boundary terms in the action, and we always assume that the fields vanish at infinity. All these relations are ones you should write down on paper yourself, stare at, and derive, to get an intuition for them.

**The overall minus sign** cannot be explained now. We will come back to it when we quantize the theory and see that it has to be there.

**It gives the Dirac equation.** Treat $`\bar{\psi}`$ as independent of $`\psi`$ (it corresponds to $`\psi^{\dagger}`$). The variation with respect to $`\bar{\psi}`$ gives the Dirac equation [(14.1)](#eq-14.1) at once. The variation with respect to $`\psi`$ gives, after an integration by parts, the complex conjugate version of the Dirac equation, acting on $`\bar{\psi}`$.

From the questions:

- The definition $`\bar{\psi} = \psi^{\dagger} \gamma^{0}`$ does not really single out the time direction. It comes from the fact that $`\gamma^{0}`$ is not Hermitian: that is why $`S`$ is not unitary, and one has to put in $`\gamma^{0}`$ in various places to compensate for it.
- A scalar can also be built from the vector $`\bar{\psi} \gamma^{\mu} \psi`$ of [(14.39)](#eq-14.39), and this is what appears in the action: contracted with $`\partial_{\mu}`$, the vector gives a scalar. That the kinetic term is a scalar can be understood in both ways. Contracting the vector with itself would also give a scalar, but one with four $`\psi`$'s, which gives rise to an interacting theory. Here we are writing down a free theory.

<a id="s-14-9"></a>

## 14.9 Classical Solutions of the Dirac Equation

<sup>[▶ 1:02:35](https://www.youtube.com/watch?v=YgyshX9T3S4&t=3755s)</sup>

This concludes our discussion of the Dirac equation itself: we have derived it, discussed how the various quantities in it transform, and found the Dirac action. So far everything is classical. The logical next step is to quantize the theory, and when we do, we will, remarkably, see fermions and the Pauli principle.

As we said before, the simplest way to quantize is to find all the classical solutions first; the classical solutions then become solutions of the operator equations, and the quantization follows. So before quantizing we find all the classical solutions of the Dirac equation. This is not like the Klein–Gordon equation, whose solutions can be written down immediately. The Dirac equation is a little more intricate, and finding all its solutions takes some effort. We will not finish today.

**14.9.1 Plane Waves**

<sup>[▶ 1:04:45](https://www.youtube.com/watch?v=YgyshX9T3S4&t=3885s)</sup>

By construction, the Dirac equation has solutions proportional to

<a id="eq-14.43"></a>

```math
e^{i k \cdot x} \quad \text{with} \quad k^{2} = - m^{2} , \qquad k^{\mu} = ( \omega_{\vec{k}} , \vec{k} ) , \qquad \text{(14.43)}
```

because squaring the Dirac equation gives the Klein–Gordon equation. But this is not enough: $`\psi`$ has four components, and the plane wave determines only one factor. We also have to determine the behavior of the four components.

We separate the solutions into two types,

<a id="eq-14.44"></a>

```math
\begin{aligned} \psi_{k}^{( + )} ( x ) &= u_{k} \, e^{i k \cdot x} && ( \text{“positive energy”} ) , \\ \psi_{k}^{( - )} ( x ) &= v_{k} \, e^{- i k \cdot x} && ( \text{“negative energy”} ) , \end{aligned} \qquad \text{(14.44)}
```

where $`u_{k}`$ and $`v_{k}`$ are four-component complex vectors: spinors like $`\psi`$, since the exponential is just a number. Because $`k`$ has positive frequency, the first is called a positive-energy solution and the second a negative-energy solution. As in the scalar case, these are only names. When we quantize the theory there are no negative-energy excitations; the actual physical excitations always have positive energy.

In the scalar case, expanding in plane waves left just a constant coefficient. Here the coefficient is a vector, and our goal is to solve for these vectors. Inserting $`\psi^{( \pm )}`$ into the Dirac equation $`( \gamma^{\mu} \partial_{\mu} - m ) \psi = 0`$ gives (suppressing the label $`k`$ on $`u`$ and $`v`$ for notational simplicity)

<a id="eq-14.45"></a>

```math
( i {k\!\!\!/} - m ) \, u = 0 , \qquad ( i {k\!\!\!/} + m ) \, v = 0 , \qquad \text{(14.45)}
```

where, as for $`{\partial\!\!\!/}`$,

<a id="eq-14.46"></a>

```math
{k\!\!\!/} = k_{\mu} \gamma^{\mu} . \qquad \text{(14.46)}
```

One can also work out the conjugate equations, which will be used later:

<a id="eq-14.47"></a>

```math
\bar{u} \, ( i {k\!\!\!/} - m ) = 0 , \qquad \bar{v} \, ( i {k\!\!\!/} + m ) = 0 . \qquad \text{(14.47)}
```

From the questions: the solutions $`\psi^{( \pm )}`$ are a basis of solutions and should indeed carry the label $`k`$, as in [(14.44)](#eq-14.44).

**14.9.2 Explicit Form of $`u_{k}`$, $`v_{k}`$: The Rest Frame**

<sup>[▶ 1:11:26](https://www.youtube.com/watch?v=YgyshX9T3S4&t=4286s)</sup>

In principle [(14.45)](#eq-14.45) can be solved by brute force: these are just $`4 \times 4`$ matrix equations, linear algebra. But physicists are often lazy, and even for a problem that can be solved we still look for shortcuts. Here there are two; we have time for only one of them today.

The simple thing to do is to consider first a particle at rest,

<a id="eq-14.48"></a>

```math
\omega = m , \qquad \vec{k} = 0 . \qquad \text{(14.48)}
```

In $`{k\!\!\!/}`$ the momentum with the lower index is contracted with $`\gamma^{\mu}`$. The upper component is $`k^{0} = \omega`$, so the lower one has a minus sign,

<a id="eq-14.49"></a>

```math
k_{\mu} = ( - \omega , \vec{k} ) , \qquad \text{(14.49)}
```

and [(14.45)](#eq-14.45) becomes

<a id="eq-14.50"></a>

```math
( - i m \gamma^{0} - m ) \, u = 0 , \qquad ( - i m \gamma^{0} + m ) \, v = 0 . \qquad \text{(14.50)}
```

The mass cancels, and we are left with

<a id="eq-14.51"></a>

```math
i \gamma^{0} u = - u , \qquad i \gamma^{0} v = v . \qquad \text{(14.51)}
```

So $`u`$ and $`v`$ are essentially the eigenvectors of $`\gamma^{0}`$. To write them explicitly we use the explicit representation of the gamma matrices

<a id="eq-14.52"></a>

```math
\gamma^{0} = \begin{pmatrix} i & 0 \\ 0 & - i \end{pmatrix} , \qquad \gamma^{i} = \begin{pmatrix} 0 & i \sigma^{i} \\ - i \sigma^{i} & 0 \end{pmatrix} , \qquad \text{(14.52)}
```

in which each entry is a $`2 \times 2`$ block. With this $`\gamma^{0}`$ the equations [(14.51)](#eq-14.51) become very simple:

<a id="eq-14.53"></a>

```math
\begin{pmatrix} 0 & 0 \\ 0 & 1 \end{pmatrix} u = 0 , \qquad \begin{pmatrix} 1 & 0 \\ 0 & 0 \end{pmatrix} v = 0 . \qquad \text{(14.53)}
```

The solutions, with a superscript $`( 0 )`$ for zero momentum, are

<a id="eq-14.54"></a>

```math
u^{( 0 )} = \begin{pmatrix} \xi \\ 0 \end{pmatrix} , \qquad v^{( 0 )} = \begin{pmatrix} 0 \\ \eta \end{pmatrix} , \qquad \text{(14.54)}
```

where $`\xi`$ and $`\eta`$ are arbitrary two-component complex vectors. We can choose a basis, for example

<a id="eq-14.55"></a>

```math
u_{1}^{( 0 )} = \begin{pmatrix} 1 \\ 0 \\ 0 \\ 0 \end{pmatrix} , \quad u_{2}^{( 0 )} = \begin{pmatrix} 0 \\ 1 \\ 0 \\ 0 \end{pmatrix} , \qquad v_{1}^{( 0 )} = \begin{pmatrix} 0 \\ 0 \\ 1 \\ 0 \end{pmatrix} , \quad v_{2}^{( 0 )} = \begin{pmatrix} 0 \\ 0 \\ 0 \\ 1 \end{pmatrix} . \qquad \text{(14.55)}
```

Once we have the vectors at $`\vec{k} = 0`$, what do we do for general $`k`$? A Lorentz boost. We know the matrix $`S`$, so for general $`k`$

<a id="eq-14.56"></a>

```math
u_{k} = S \, u^{( 0 )} , \qquad v_{k} = S \, v^{( 0 )} . \qquad \text{(14.56)}
```

This is more easily said than done. Finding the solution at zero momentum and then boosting sounds like a great idea, but carrying out the boost is still a little tedious; it is doable, and a little simpler than solving the original equations by brute force. There is, however, a still simpler method, with which one can just guess the solution of the full equation without doing any calculation. We have no time for it today and will talk about it next time, after the spring break.

---

[← Lecture 13 Notes](16a-lecture-13-notes.md) · [Contents](00-contents.md) · [Lecture 14: transcript](17-lecture-14-lorentz-covariance-of-the-dirac-equation.md) · [Lecture 15 Notes →](18a-lecture-15-notes.md)
